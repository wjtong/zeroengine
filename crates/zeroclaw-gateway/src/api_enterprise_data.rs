use super::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path as FsPath, PathBuf};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_postgres::NoTls;
use uuid::Uuid;
use zeroclaw_config::secrets::SecretStore;

type ApiResult<T> = Result<Json<T>, (StatusCode, Json<Value>)>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorCategory {
    Relational,
    BigData,
    ObjectStorage,
    FileStorage,
    Saas,
    Stream,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorFieldType {
    Text,
    Password,
    Number,
    Select,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorField {
    pub key: &'static str,
    pub label: &'static str,
    pub placeholder: Option<&'static str>,
    #[serde(rename = "type")]
    pub field_type: ConnectorFieldType,
    pub required: bool,
    pub options: Vec<&'static str>,
    pub secret_ref: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectorDefinition {
    pub id: &'static str,
    pub label: &'static str,
    pub category: ConnectorCategory,
    pub summary: &'static str,
    pub supports_test: bool,
    pub supports_discovery: bool,
    pub supports_preview: bool,
    pub fields: Vec<ConnectorField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseDataSource {
    pub id: String,
    pub name: String,
    pub connector_id: String,
    pub environment: String,
    pub owner: String,
    pub policy: String,
    pub description: String,
    pub params: BTreeMap<String, String>,
    pub status: String,
    pub last_test_status: Option<String>,
    pub last_test_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDataSourceBody {
    pub name: String,
    pub connector_id: String,
    #[serde(default = "default_environment")]
    pub environment: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default = "default_policy")]
    pub policy: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct DeleteDataSourceResult {
    pub id: String,
    pub deleted: bool,
}

#[derive(Debug, Serialize)]
pub struct ConnectorTestResult {
    pub status: String,
    pub message: String,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DiscoveryResult {
    pub connector_id: String,
    pub objects: Vec<DiscoveredObject>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DiscoveredObject {
    pub name: String,
    pub object_type: String,
    pub columns: Vec<DiscoveredColumn>,
}

#[derive(Debug, Serialize)]
pub struct DiscoveredColumn {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
pub struct PreviewBody {
    pub object: String,
    #[serde(default = "default_preview_limit")]
    pub limit: u32,
}

#[derive(Debug, Serialize)]
pub struct PreviewResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub limit: u32,
    pub message: String,
}

pub async fn handle_connectors() -> Json<Vec<ConnectorDefinition>> {
    Json(connector_catalog())
}

pub async fn handle_data_sources_list(
    State(state): State<AppState>,
) -> ApiResult<Vec<EnterpriseDataSource>> {
    let store = store_from_state(&state)?;
    store.list().map(Json).map_err(internal_error)
}

pub async fn handle_data_sources_create(
    State(state): State<AppState>,
    Json(body): Json<CreateDataSourceBody>,
) -> ApiResult<EnterpriseDataSource> {
    let connector =
        connector_by_id(&body.connector_id).ok_or_else(|| bad_request("unknown connector"))?;
    validate_body(&body, &connector)?;
    let store = store_from_state(&state)?;
    store
        .create(body, &connector)
        .map(Json)
        .map_err(internal_error)
}

pub async fn handle_data_source_update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CreateDataSourceBody>,
) -> ApiResult<EnterpriseDataSource> {
    let connector =
        connector_by_id(&body.connector_id).ok_or_else(|| bad_request("unknown connector"))?;
    validate_body(&body, &connector)?;
    let store = store_from_state(&state)?;
    store
        .update(&id, body, &connector)
        .map_err(internal_error)?
        .ok_or_else(not_found)
        .map(Json)
}

pub async fn handle_data_source_delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<DeleteDataSourceResult> {
    let store = store_from_state(&state)?;
    if !store.delete(&id).map_err(internal_error)? {
        return Err(not_found());
    }
    Ok(Json(DeleteDataSourceResult { id, deleted: true }))
}

pub async fn handle_data_source_test(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<ConnectorTestResult> {
    let store = store_from_state(&state)?;
    let source = store
        .get_raw(&id)
        .map_err(internal_error)?
        .ok_or_else(not_found)?;
    let result = test_source(&source, &store).await;
    let checked_at = Utc::now();
    let response = match result {
        Ok(message) => ConnectorTestResult {
            status: "healthy".into(),
            message,
            checked_at,
        },
        Err(message) => ConnectorTestResult {
            status: "failed".into(),
            message,
            checked_at,
        },
    };
    store
        .record_test_result(&id, &response.status, &response.message)
        .map_err(internal_error)?;
    Ok(Json(response))
}

pub async fn handle_data_source_discover(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<DiscoveryResult> {
    let store = store_from_state(&state)?;
    let source = store
        .get_raw(&id)
        .map_err(internal_error)?
        .ok_or_else(not_found)?;
    discover_source(&source, &store)
        .await
        .map(Json)
        .map_err(bad_request)
}

pub async fn handle_data_source_preview(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PreviewBody>,
) -> ApiResult<PreviewResult> {
    let store = store_from_state(&state)?;
    let source = store
        .get_raw(&id)
        .map_err(internal_error)?
        .ok_or_else(not_found)?;
    preview_source(&source, body, &store)
        .await
        .map(Json)
        .map_err(bad_request)
}

fn store_from_state(state: &AppState) -> Result<EnterpriseDataStore, (StatusCode, Json<Value>)> {
    let config = state.config.read();
    let data_dir = config.data_dir.clone();
    let secret_store_dir = config
        .config_path
        .parent()
        .map_or_else(|| data_dir.clone(), FsPath::to_path_buf);
    EnterpriseDataStore::open(&data_dir, secret_store_dir, config.secrets.encrypt)
        .map_err(internal_error)
}

fn connector_catalog() -> Vec<ConnectorDefinition> {
    vec![
        connector(
            "postgresql",
            "PostgreSQL",
            ConnectorCategory::Relational,
            "Operational databases, marts, and PostgreSQL-compatible warehouses.",
            true,
            true,
            true,
            vec![
                field(
                    "host",
                    "Host",
                    "db.company.internal",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "port",
                    "Port",
                    "5432",
                    ConnectorFieldType::Number,
                    true,
                    false,
                    &[],
                ),
                field(
                    "database",
                    "Database",
                    "finance",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "schema",
                    "Schema",
                    "public",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "username",
                    "Username",
                    "readonly_user",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "secretRef",
                    "Password",
                    "Enter password or env://POSTGRES_PASSWORD",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
                field(
                    "sslMode",
                    "SSL mode",
                    "",
                    ConnectorFieldType::Select,
                    false,
                    false,
                    &["require", "prefer", "disable"],
                ),
            ],
        ),
        connector(
            "oracle",
            "Oracle",
            ConnectorCategory::Relational,
            "Enterprise Oracle databases using service name or SID.",
            true,
            false,
            false,
            vec![
                field(
                    "host",
                    "Host",
                    "oracle.company.internal",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "port",
                    "Port",
                    "1521",
                    ConnectorFieldType::Number,
                    true,
                    false,
                    &[],
                ),
                field(
                    "serviceName",
                    "Service name",
                    "ORCLPDB1",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "username",
                    "Username",
                    "readonly_user",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "secretRef",
                    "Password",
                    "Enter password or vault://data/oracle-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
                field(
                    "walletRef",
                    "Wallet secret",
                    "vault://data/oracle-wallet",
                    ConnectorFieldType::Password,
                    false,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "mysql",
            "MySQL",
            ConnectorCategory::Relational,
            "MySQL and compatible operational databases.",
            true,
            false,
            false,
            vec![
                field(
                    "host",
                    "Host",
                    "mysql.company.internal",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "port",
                    "Port",
                    "3306",
                    ConnectorFieldType::Number,
                    true,
                    false,
                    &[],
                ),
                field(
                    "database",
                    "Database",
                    "crm",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "username",
                    "Username",
                    "readonly_user",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "secretRef",
                    "Password",
                    "Enter password or vault://data/mysql-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "sqlserver",
            "SQL Server",
            ConnectorCategory::Relational,
            "Microsoft SQL Server databases.",
            true,
            false,
            false,
            vec![
                field(
                    "host",
                    "Host",
                    "sqlserver.company.internal",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "port",
                    "Port",
                    "1433",
                    ConnectorFieldType::Number,
                    true,
                    false,
                    &[],
                ),
                field(
                    "database",
                    "Database",
                    "erp",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "domain",
                    "Domain",
                    "CORP",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "username",
                    "Username",
                    "readonly_user",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "secretRef",
                    "Password",
                    "Enter password or vault://data/sqlserver-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
                field(
                    "encrypt",
                    "Encryption",
                    "",
                    ConnectorFieldType::Select,
                    false,
                    false,
                    &["required", "optional", "disabled"],
                ),
            ],
        ),
        connector(
            "hive",
            "Hive",
            ConnectorCategory::BigData,
            "Hive metastore and warehouse tables.",
            true,
            false,
            false,
            vec![
                field(
                    "metastoreUri",
                    "Metastore URI",
                    "thrift://hive-metastore:9083",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "warehousePath",
                    "Warehouse path",
                    "hdfs://warehouse/tablespace/managed/hive",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "authMode",
                    "Auth mode",
                    "",
                    ConnectorFieldType::Select,
                    true,
                    false,
                    &["kerberos", "ldap", "none"],
                ),
                field(
                    "principal",
                    "Principal",
                    "hive/_HOST@COMPANY.COM",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "keytabRef",
                    "Keytab secret",
                    "vault://data/hive-keytab",
                    ConnectorFieldType::Password,
                    false,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "iceberg",
            "Apache Iceberg",
            ConnectorCategory::BigData,
            "Iceberg catalogs over object storage or lakehouse infrastructure.",
            true,
            false,
            false,
            vec![
                field(
                    "catalogType",
                    "Catalog type",
                    "",
                    ConnectorFieldType::Select,
                    true,
                    false,
                    &["rest", "hive", "glue", "nessie"],
                ),
                field(
                    "catalogUri",
                    "Catalog URI",
                    "https://iceberg-catalog.company.internal",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "warehouse",
                    "Warehouse",
                    "s3://lakehouse/warehouse",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "credentialRef",
                    "Credential secret",
                    "vault://data/iceberg-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "s3",
            "Amazon S3",
            ConnectorCategory::ObjectStorage,
            "Buckets, prefixes, parquet, csv, json, and document assets.",
            true,
            false,
            false,
            vec![
                field(
                    "bucket",
                    "Bucket",
                    "company-data-lake",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "prefix",
                    "Prefix",
                    "finance/",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "region",
                    "Region",
                    "us-east-1",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "credentialRef",
                    "Credential secret",
                    "vault://data/s3-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "gcs",
            "Google Cloud Storage",
            ConnectorCategory::ObjectStorage,
            "GCS buckets for files, tables, and lakehouse objects.",
            true,
            false,
            false,
            vec![
                field(
                    "bucket",
                    "Bucket",
                    "company-data-lake",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "prefix",
                    "Prefix",
                    "reports/",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
                field(
                    "projectId",
                    "Project ID",
                    "enterprise-prod",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "serviceAccountRef",
                    "Service account secret",
                    "vault://data/gcs-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "sftp",
            "SFTP",
            ConnectorCategory::FileStorage,
            "Partner or internal file drops over SSH.",
            true,
            false,
            false,
            vec![
                field(
                    "host",
                    "Host",
                    "sftp.partner.example",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "port",
                    "Port",
                    "22",
                    ConnectorFieldType::Number,
                    true,
                    false,
                    &[],
                ),
                field(
                    "rootPath",
                    "Root path",
                    "/exports/finance",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "username",
                    "Username",
                    "readonly_user",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "privateKeyRef",
                    "Private key secret",
                    "vault://data/sftp-key",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "salesforce",
            "Salesforce",
            ConnectorCategory::Saas,
            "CRM objects and reports through Salesforce APIs.",
            true,
            false,
            false,
            vec![
                field(
                    "instanceUrl",
                    "Instance URL",
                    "https://company.my.salesforce.com",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "authMode",
                    "Auth mode",
                    "",
                    ConnectorFieldType::Select,
                    true,
                    false,
                    &["oauth", "jwt-bearer"],
                ),
                field(
                    "clientId",
                    "Client ID",
                    "connected-app-id",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "credentialRef",
                    "Credential secret",
                    "vault://data/salesforce-ro",
                    ConnectorFieldType::Password,
                    true,
                    true,
                    &[],
                ),
            ],
        ),
        connector(
            "kafka",
            "Kafka",
            ConnectorCategory::Stream,
            "Event streams, topics, and schema-registry backed payloads.",
            true,
            false,
            false,
            vec![
                field(
                    "bootstrapServers",
                    "Bootstrap servers",
                    "broker1:9092,broker2:9092",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "topicPattern",
                    "Topic pattern",
                    "orders.*",
                    ConnectorFieldType::Text,
                    true,
                    false,
                    &[],
                ),
                field(
                    "securityProtocol",
                    "Security protocol",
                    "",
                    ConnectorFieldType::Select,
                    true,
                    false,
                    &["SASL_SSL", "SSL", "PLAINTEXT"],
                ),
                field(
                    "credentialRef",
                    "Credential secret",
                    "vault://data/kafka-ro",
                    ConnectorFieldType::Password,
                    false,
                    true,
                    &[],
                ),
                field(
                    "schemaRegistryUrl",
                    "Schema registry URL",
                    "https://schema-registry.company.internal",
                    ConnectorFieldType::Text,
                    false,
                    false,
                    &[],
                ),
            ],
        ),
    ]
}

fn connector(
    id: &'static str,
    label: &'static str,
    category: ConnectorCategory,
    summary: &'static str,
    supports_test: bool,
    supports_discovery: bool,
    supports_preview: bool,
    fields: Vec<ConnectorField>,
) -> ConnectorDefinition {
    ConnectorDefinition {
        id,
        label,
        category,
        summary,
        supports_test,
        supports_discovery,
        supports_preview,
        fields,
    }
}

fn field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    field_type: ConnectorFieldType,
    required: bool,
    secret_ref: bool,
    options: &[&'static str],
) -> ConnectorField {
    ConnectorField {
        key,
        label,
        placeholder: (!placeholder.is_empty()).then_some(placeholder),
        field_type,
        required,
        options: options.to_vec(),
        secret_ref,
    }
}

fn connector_by_id(id: &str) -> Option<ConnectorDefinition> {
    connector_catalog()
        .into_iter()
        .find(|connector| connector.id == id)
}

fn validate_body(
    body: &CreateDataSourceBody,
    connector: &ConnectorDefinition,
) -> Result<(), (StatusCode, Json<Value>)> {
    if body.name.trim().is_empty() {
        return Err(bad_request("name is required"));
    }
    for field in &connector.fields {
        let value = body.params.get(field.key).map_or("", String::as_str).trim();
        if field.required && value.is_empty() {
            return Err(bad_request(format!("{} is required", field.label)));
        }
    }
    Ok(())
}

fn is_external_secret_reference(value: &str) -> bool {
    value.starts_with("env://")
        || value.starts_with("vault://")
        || value.starts_with("aws-sm://")
        || value.starts_with("gcp-sm://")
        || value.starts_with("secret://")
}

async fn test_source(
    source: &EnterpriseDataSource,
    store: &EnterpriseDataStore,
) -> Result<String, String> {
    validate_read_only_policy(source)?;
    match source.connector_id.as_str() {
        "postgresql" => {
            let (client, connection) = connect_postgres(source, store).await?;
            tokio::spawn(async move {
                let _ = connection.await;
            });
            client
                .query_one("SELECT 1", &[])
                .await
                .map_err(|err| format!("PostgreSQL test query failed: {err}"))?;
            Ok("PostgreSQL connection succeeded with read-only test query".into())
        }
        "oracle" | "mysql" | "sqlserver" | "sftp" => {
            let host = param(source, "host").ok_or("host is required")?;
            let port = param(source, "port").ok_or("port is required")?;
            tcp_check(host, port).await?;
            Ok(format!(
                "{} TCP connectivity succeeded",
                source.connector_id
            ))
        }
        "kafka" => {
            let bootstrap =
                param(source, "bootstrapServers").ok_or("bootstrapServers is required")?;
            let (host, port) =
                split_host_port(bootstrap.split(',').next().unwrap_or(bootstrap), "9092")?;
            tcp_check(&host, &port).await?;
            Ok("Kafka bootstrap TCP connectivity succeeded".into())
        }
        "hive" => {
            let uri = param(source, "metastoreUri").ok_or("metastoreUri is required")?;
            let (host, port) = uri_host_port(uri, "9083")?;
            tcp_check(&host, &port).await?;
            Ok("Hive metastore TCP connectivity succeeded".into())
        }
        "iceberg" => {
            let uri = param(source, "catalogUri").ok_or("catalogUri is required")?;
            let (host, port) = uri_host_port(uri, "443")?;
            tcp_check(&host, &port).await?;
            Ok("Iceberg catalog endpoint TCP connectivity succeeded".into())
        }
        "salesforce" => {
            let uri = param(source, "instanceUrl").ok_or("instanceUrl is required")?;
            let (host, port) = uri_host_port(uri, "443")?;
            tcp_check(&host, &port).await?;
            Ok("Salesforce endpoint TCP connectivity succeeded".into())
        }
        "s3" | "gcs" => Ok(format!(
            "{} registration is valid; signed object-store execution requires the cloud SDK driver",
            source.connector_id
        )),
        _ => Ok(format!(
            "{} connector registration is valid; runtime driver execution is not enabled in this build",
            source.connector_id
        )),
    }
}

async fn discover_source(
    source: &EnterpriseDataSource,
    store: &EnterpriseDataStore,
) -> Result<DiscoveryResult, String> {
    validate_read_only_policy(source)?;
    if source.connector_id != "postgresql" {
        return Err(format!(
            "{} discovery requires a connector driver that is not enabled in this build",
            source.connector_id
        ));
    }
    let schema = param(source, "schema").unwrap_or("public");
    let (client, connection) = connect_postgres(source, store).await?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    let rows = client
        .query(
            "SELECT table_name, column_name, data_type, is_nullable
             FROM information_schema.columns
             WHERE table_schema = $1
             ORDER BY table_name, ordinal_position
             LIMIT 1000",
            &[&schema],
        )
        .await
        .map_err(|err| format!("PostgreSQL discovery failed: {err}"))?;
    let mut objects: BTreeMap<String, Vec<DiscoveredColumn>> = BTreeMap::new();
    for row in rows {
        let table: String = row.get(0);
        objects.entry(table).or_default().push(DiscoveredColumn {
            name: row.get(1),
            data_type: row.get(2),
            nullable: row.get::<_, String>(3) == "YES",
        });
    }
    Ok(DiscoveryResult {
        connector_id: source.connector_id.clone(),
        objects: objects
            .into_iter()
            .map(|(name, columns)| DiscoveredObject {
                name,
                object_type: "table".into(),
                columns,
            })
            .collect(),
        message: format!("Discovered PostgreSQL schema {schema}"),
    })
}

async fn preview_source(
    source: &EnterpriseDataSource,
    body: PreviewBody,
    store: &EnterpriseDataStore,
) -> Result<PreviewResult, String> {
    validate_read_only_policy(source)?;
    if source.connector_id != "postgresql" {
        return Err(format!(
            "{} preview requires a connector driver that is not enabled in this build",
            source.connector_id
        ));
    }
    let schema = param(source, "schema").unwrap_or("public");
    let object = sanitize_sql_identifier(&body.object)?;
    let schema = sanitize_sql_identifier(schema)?;
    let limit = body.limit.clamp(1, 100);
    let sql = format!("SELECT * FROM \"{schema}\".\"{object}\" LIMIT {limit}");
    let (client, connection) = connect_postgres(source, store).await?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    let rows = client
        .query(&sql, &[])
        .await
        .map_err(|err| format!("PostgreSQL preview failed: {err}"))?;
    let columns = rows
        .first()
        .map(|row| {
            row.columns()
                .iter()
                .map(|column| column.name().to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let values = rows
        .iter()
        .map(|row| {
            (0..row.len())
                .map(|idx| postgres_cell_to_json(row, idx))
                .collect::<Vec<_>>()
        })
        .collect();
    Ok(PreviewResult {
        columns,
        rows: values,
        limit,
        message: "Preview executed with generated read-only SELECT".into(),
    })
}

async fn connect_postgres(
    source: &EnterpriseDataSource,
    store: &EnterpriseDataStore,
) -> Result<
    (
        tokio_postgres::Client,
        tokio_postgres::Connection<tokio_postgres::Socket, tokio_postgres::tls::NoTlsStream>,
    ),
    String,
> {
    let password = resolve_secret(param(source, "secretRef").unwrap_or(""), store)?;
    let host = param(source, "host").ok_or("host is required")?;
    let port = param(source, "port").unwrap_or("5432");
    let dbname = param(source, "database").ok_or("database is required")?;
    let user = param(source, "username").ok_or("username is required")?;
    let ssl_mode = param(source, "sslMode").unwrap_or("disable");
    let config = format!(
        "host={} port={} dbname={} user={} password={} sslmode={}",
        escape_pg_config(host),
        escape_pg_config(port),
        escape_pg_config(dbname),
        escape_pg_config(user),
        escape_pg_config(&password),
        escape_pg_config(ssl_mode),
    );
    tokio_postgres::connect(&config, NoTls)
        .await
        .map_err(|err| format!("PostgreSQL connection failed: {err}"))
}

fn validate_read_only_policy(source: &EnterpriseDataSource) -> Result<(), String> {
    if !source.policy.to_ascii_lowercase().contains("read") {
        return Err("data source policy must be read-only".into());
    }
    Ok(())
}

fn resolve_secret(secret_value: &str, store: &EnterpriseDataStore) -> Result<String, String> {
    if let Some(env_name) = secret_value.strip_prefix("env://") {
        return std::env::var(env_name)
            .map_err(|_| format!("environment secret {env_name} is not set"));
    }
    if is_external_secret_reference(secret_value) {
        return Err(format!(
            "{} secret references are not resolved by this local runtime yet",
            secret_value
                .split_once("://")
                .map_or("external", |(scheme, _)| scheme)
        ));
    }
    store
        .decrypt_secret(secret_value)
        .map_err(|err| format!("secret decryption failed: {err}"))
}

async fn tcp_check(host: &str, port: &str) -> Result<(), String> {
    let addr = format!("{}:{}", host.trim(), port.trim());
    timeout(Duration::from_secs(5), TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("TCP connectivity timed out for {addr}"))?
        .map(|_| ())
        .map_err(|err| format!("TCP connectivity failed for {addr}: {err}"))
}

fn uri_host_port(uri: &str, default_port: &str) -> Result<(String, String), String> {
    let without_scheme = uri
        .split_once("://")
        .map_or(uri, |(_, rest)| rest)
        .split('/')
        .next()
        .unwrap_or(uri)
        .trim();
    split_host_port(without_scheme, default_port)
}

fn split_host_port(value: &str, default_port: &str) -> Result<(String, String), String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("host is required".into());
    }
    if let Some((host, port)) = trimmed.rsplit_once(':')
        && !host.is_empty()
        && !port.is_empty()
    {
        return Ok((host.to_string(), port.to_string()));
    }
    Ok((trimmed.to_string(), default_port.to_string()))
}

fn param<'a>(source: &'a EnterpriseDataSource, key: &str) -> Option<&'a str> {
    source
        .params
        .get(key)
        .map(String::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn sanitize_sql_identifier(value: &str) -> Result<String, String> {
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(
            "SQL identifiers may contain only ASCII letters, digits, and underscores".into(),
        );
    }
    Ok(value.to_string())
}

fn escape_pg_config(value: &str) -> String {
    value.replace('\\', "\\\\").replace(' ', "\\ ")
}

fn postgres_cell_to_json(row: &tokio_postgres::Row, idx: usize) -> Value {
    if let Ok(value) = row.try_get::<_, Option<String>>(idx) {
        return value.map_or(Value::Null, Value::String);
    }
    if let Ok(value) = row.try_get::<_, Option<i64>>(idx) {
        return value.map_or(Value::Null, |n| json!(n));
    }
    if let Ok(value) = row.try_get::<_, Option<i32>>(idx) {
        return value.map_or(Value::Null, |n| json!(n));
    }
    if let Ok(value) = row.try_get::<_, Option<f64>>(idx) {
        return value.map_or(Value::Null, |n| json!(n));
    }
    if let Ok(value) = row.try_get::<_, Option<bool>>(idx) {
        return value.map_or(Value::Null, |n| json!(n));
    }
    Value::String("<unsupported>".into())
}

fn default_environment() -> String {
    "Production".into()
}

fn default_policy() -> String {
    "Read-only".into()
}

fn default_preview_limit() -> u32 {
    20
}

fn bad_request(message: impl Into<String>) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "code": "enterprise_data_bad_request", "message": message.into() })),
    )
}

fn not_found() -> (StatusCode, Json<Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "code": "enterprise_data_not_found", "message": "data source not found" })),
    )
}

fn internal_error(error: impl std::fmt::Display) -> (StatusCode, Json<Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "code": "enterprise_data_internal_error", "message": error.to_string() })),
    )
}

struct EnterpriseDataStore {
    db_path: PathBuf,
    secret_store: SecretStore,
}

impl EnterpriseDataStore {
    fn open(
        data_dir: &FsPath,
        secret_store_dir: PathBuf,
        encrypt_secrets: bool,
    ) -> anyhow::Result<Self> {
        let enterprise_dir = data_dir.join("enterprise");
        std::fs::create_dir_all(&enterprise_dir)?;
        let db_path = enterprise_dir.join("enterprise.db");
        let store = Self {
            db_path,
            secret_store: SecretStore::new(&secret_store_dir, encrypt_secrets),
        };
        let conn = store.connection()?;
        Self::init_schema(&conn)?;
        Ok(store)
    }

    fn connection(&self) -> anyhow::Result<Connection> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA temp_store = MEMORY;",
        )?;
        Ok(conn)
    }

    fn init_schema(conn: &Connection) -> anyhow::Result<()> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS enterprise_data_sources (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                connector_id TEXT NOT NULL,
                environment TEXT NOT NULL,
                owner TEXT NOT NULL,
                policy TEXT NOT NULL,
                description TEXT NOT NULL,
                params_json TEXT NOT NULL,
                status TEXT NOT NULL,
                last_test_status TEXT,
                last_test_message TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_enterprise_data_sources_connector
                ON enterprise_data_sources(connector_id);
             CREATE INDEX IF NOT EXISTS idx_enterprise_data_sources_updated
                ON enterprise_data_sources(updated_at);",
        )?;
        Ok(())
    }

    fn list(&self) -> anyhow::Result<Vec<EnterpriseDataSource>> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, connector_id, environment, owner, policy, description,
                    params_json, status, last_test_status, last_test_message, created_at, updated_at
             FROM enterprise_data_sources
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], row_to_source)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map(|sources| {
                sources
                    .into_iter()
                    .map(mask_secret_params)
                    .collect::<Vec<_>>()
            })
            .map_err(Into::into)
    }

    fn get_raw(&self, id: &str) -> anyhow::Result<Option<EnterpriseDataSource>> {
        let conn = self.connection()?;
        conn.query_row(
            "SELECT id, name, connector_id, environment, owner, policy, description,
                    params_json, status, last_test_status, last_test_message, created_at, updated_at
             FROM enterprise_data_sources
             WHERE id = ?1",
            params![id],
            row_to_source,
        )
        .optional()
        .map_err(Into::into)
    }

    fn create(
        &self,
        body: CreateDataSourceBody,
        connector: &ConnectorDefinition,
    ) -> anyhow::Result<EnterpriseDataSource> {
        let conn = self.connection()?;
        let now = Utc::now();
        let params = self.prepare_params(body.params, connector)?;
        let source = EnterpriseDataSource {
            id: format!("ds_{}", Uuid::new_v4().simple()),
            name: body.name.trim().to_string(),
            connector_id: body.connector_id,
            environment: body.environment.trim().to_string(),
            owner: body.owner.trim().to_string(),
            policy: body.policy.trim().to_string(),
            description: body.description.trim().to_string(),
            params,
            status: "draft".into(),
            last_test_status: None,
            last_test_message: None,
            created_at: now,
            updated_at: now,
        };
        conn.execute(
            "INSERT INTO enterprise_data_sources
             (id, name, connector_id, environment, owner, policy, description, params_json,
              status, last_test_status, last_test_message, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                source.id,
                source.name,
                source.connector_id,
                source.environment,
                source.owner,
                source.policy,
                source.description,
                serde_json::to_string(&source.params)?,
                source.status,
                source.last_test_status,
                source.last_test_message,
                source.created_at.to_rfc3339(),
                source.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(mask_secret_params(source))
    }

    fn update(
        &self,
        id: &str,
        body: CreateDataSourceBody,
        connector: &ConnectorDefinition,
    ) -> anyhow::Result<Option<EnterpriseDataSource>> {
        let Some(existing) = self.get_raw(id)? else {
            return Ok(None);
        };
        let conn = self.connection()?;
        let updated_at = Utc::now();
        let params = self.prepare_update_params(body.params, connector, &existing)?;
        let source = EnterpriseDataSource {
            id: existing.id,
            name: body.name.trim().to_string(),
            connector_id: body.connector_id,
            environment: body.environment.trim().to_string(),
            owner: body.owner.trim().to_string(),
            policy: body.policy.trim().to_string(),
            description: body.description.trim().to_string(),
            params,
            status: "draft".into(),
            last_test_status: None,
            last_test_message: None,
            created_at: existing.created_at,
            updated_at,
        };
        conn.execute(
            "UPDATE enterprise_data_sources
             SET name = ?2, connector_id = ?3, environment = ?4, owner = ?5, policy = ?6,
                 description = ?7, params_json = ?8, status = ?9, last_test_status = NULL,
                 last_test_message = NULL, updated_at = ?10
             WHERE id = ?1",
            params![
                source.id,
                source.name,
                source.connector_id,
                source.environment,
                source.owner,
                source.policy,
                source.description,
                serde_json::to_string(&source.params)?,
                source.status,
                source.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(Some(mask_secret_params(source)))
    }

    fn delete(&self, id: &str) -> anyhow::Result<bool> {
        let conn = self.connection()?;
        let affected = conn.execute(
            "DELETE FROM enterprise_data_sources WHERE id = ?1",
            params![id],
        )?;
        Ok(affected > 0)
    }

    fn record_test_result(&self, id: &str, status: &str, message: &str) -> anyhow::Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "UPDATE enterprise_data_sources
             SET status = ?2, last_test_status = ?2, last_test_message = ?3, updated_at = ?4
             WHERE id = ?1",
            params![id, status, message, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    fn prepare_params(
        &self,
        params: BTreeMap<String, String>,
        connector: &ConnectorDefinition,
    ) -> anyhow::Result<BTreeMap<String, String>> {
        let mut prepared = BTreeMap::new();
        for field in &connector.fields {
            if let Some(value) = params.get(field.key) {
                let value = if field.secret_ref {
                    self.store_secret_value(value)?
                } else {
                    value.trim().to_string()
                };
                prepared.insert(field.key.to_string(), value);
            }
        }
        for (key, value) in params {
            prepared
                .entry(key)
                .or_insert_with(|| value.trim().to_string());
        }
        Ok(prepared)
    }

    fn prepare_update_params(
        &self,
        params: BTreeMap<String, String>,
        connector: &ConnectorDefinition,
        existing: &EnterpriseDataSource,
    ) -> anyhow::Result<BTreeMap<String, String>> {
        let mut prepared = BTreeMap::new();
        for field in &connector.fields {
            if let Some(value) = params.get(field.key) {
                let value = if field.secret_ref {
                    if value == SECRET_MASK {
                        existing.params.get(field.key).cloned().unwrap_or_default()
                    } else {
                        self.store_secret_value(value)?
                    }
                } else {
                    value.trim().to_string()
                };
                prepared.insert(field.key.to_string(), value);
            }
        }
        for (key, value) in params {
            prepared
                .entry(key)
                .or_insert_with(|| value.trim().to_string());
        }
        Ok(prepared)
    }

    fn store_secret_value(&self, value: &str) -> anyhow::Result<String> {
        if value.trim().is_empty()
            || is_external_secret_reference(value)
            || SecretStore::is_encrypted(value)
        {
            return Ok(value.to_string());
        }
        self.secret_store.encrypt(value)
    }

    fn decrypt_secret(&self, value: &str) -> anyhow::Result<String> {
        self.secret_store.decrypt(value)
    }
}

const SECRET_MASK: &str = "<secret set>";

fn mask_secret_params(mut source: EnterpriseDataSource) -> EnterpriseDataSource {
    if let Some(connector) = connector_by_id(&source.connector_id) {
        for field in connector.fields {
            if field.secret_ref
                && source
                    .params
                    .get(field.key)
                    .is_some_and(|value| !value.is_empty())
            {
                source
                    .params
                    .insert(field.key.to_string(), SECRET_MASK.to_string());
            }
        }
    }
    source
}

fn row_to_source(row: &rusqlite::Row<'_>) -> rusqlite::Result<EnterpriseDataSource> {
    let params_json: String = row.get(7)?;
    let created_at = parse_rfc3339(row.get::<_, String>(11)?);
    let updated_at = parse_rfc3339(row.get::<_, String>(12)?);
    Ok(EnterpriseDataSource {
        id: row.get(0)?,
        name: row.get(1)?,
        connector_id: row.get(2)?,
        environment: row.get(3)?,
        owner: row.get(4)?,
        policy: row.get(5)?,
        description: row.get(6)?,
        params: serde_json::from_str(&params_json).unwrap_or_default(),
        status: row.get(8)?,
        last_test_status: row.get(9)?,
        last_test_message: row.get(10)?,
        created_at,
        updated_at,
    })
}

fn parse_rfc3339(value: String) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn store_persists_data_sources() {
        let dir = TempDir::new().unwrap();
        let store = EnterpriseDataStore::open(dir.path(), dir.path().to_path_buf(), true).unwrap();
        let mut params = BTreeMap::new();
        params.insert("host".into(), "localhost".into());
        params.insert("port".into(), "5432".into());
        params.insert("database".into(), "finance".into());
        params.insert("username".into(), "readonly".into());
        params.insert("secretRef".into(), "env://PG_PASSWORD".into());
        let created = store
            .create(
                CreateDataSourceBody {
                    name: "Finance".into(),
                    connector_id: "postgresql".into(),
                    environment: "Production".into(),
                    owner: "Data".into(),
                    policy: "Read-only".into(),
                    description: String::new(),
                    params,
                },
                &connector_by_id("postgresql").unwrap(),
            )
            .unwrap();

        let reopened =
            EnterpriseDataStore::open(dir.path(), dir.path().to_path_buf(), true).unwrap();
        let sources = reopened.list().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].id, created.id);
        assert_eq!(sources[0].params["secretRef"], SECRET_MASK);
        let raw = reopened.get_raw(&created.id).unwrap().unwrap();
        assert_eq!(raw.params["secretRef"], "env://PG_PASSWORD");
    }

    #[test]
    fn manual_secret_values_are_encrypted_and_masked() {
        let dir = TempDir::new().unwrap();
        let store = EnterpriseDataStore::open(dir.path(), dir.path().to_path_buf(), true).unwrap();
        let mut params = BTreeMap::new();
        params.insert("host".into(), "localhost".into());
        params.insert("port".into(), "5432".into());
        params.insert("database".into(), "finance".into());
        params.insert("username".into(), "readonly".into());
        params.insert("secretRef".into(), "manual-password".into());
        let created = store
            .create(
                CreateDataSourceBody {
                    name: "Finance".into(),
                    connector_id: "postgresql".into(),
                    environment: "Production".into(),
                    owner: "Data".into(),
                    policy: "Read-only".into(),
                    description: String::new(),
                    params,
                },
                &connector_by_id("postgresql").unwrap(),
            )
            .unwrap();

        assert_eq!(created.params["secretRef"], SECRET_MASK);
        let raw = store.get_raw(&created.id).unwrap().unwrap();
        assert!(SecretStore::is_encrypted(&raw.params["secretRef"]));
        assert_eq!(
            store.decrypt_secret(&raw.params["secretRef"]).unwrap(),
            "manual-password"
        );
    }

    #[test]
    fn update_preserves_masked_secret_and_delete_removes_source() {
        let dir = TempDir::new().unwrap();
        let store = EnterpriseDataStore::open(dir.path(), dir.path().to_path_buf(), true).unwrap();
        let connector = connector_by_id("postgresql").unwrap();
        let mut params = BTreeMap::new();
        params.insert("host".into(), "localhost".into());
        params.insert("port".into(), "5432".into());
        params.insert("database".into(), "finance".into());
        params.insert("username".into(), "readonly".into());
        params.insert("secretRef".into(), "manual-password".into());
        let created = store
            .create(
                CreateDataSourceBody {
                    name: "Finance".into(),
                    connector_id: "postgresql".into(),
                    environment: "Production".into(),
                    owner: "Data".into(),
                    policy: "Read-only".into(),
                    description: String::new(),
                    params,
                },
                &connector,
            )
            .unwrap();
        let original_secret = store
            .get_raw(&created.id)
            .unwrap()
            .unwrap()
            .params
            .remove("secretRef")
            .unwrap();

        let mut update_params = BTreeMap::new();
        update_params.insert("host".into(), "db.internal".into());
        update_params.insert("port".into(), "5432".into());
        update_params.insert("database".into(), "finance".into());
        update_params.insert("username".into(), "readonly".into());
        update_params.insert("secretRef".into(), SECRET_MASK.into());
        let updated = store
            .update(
                &created.id,
                CreateDataSourceBody {
                    name: "Finance updated".into(),
                    connector_id: "postgresql".into(),
                    environment: "Production".into(),
                    owner: "Data".into(),
                    policy: "Read-only".into(),
                    description: "Updated".into(),
                    params: update_params,
                },
                &connector,
            )
            .unwrap()
            .unwrap();

        assert_eq!(updated.name, "Finance updated");
        let raw = store.get_raw(&created.id).unwrap().unwrap();
        assert_eq!(raw.params["secretRef"], original_secret);
        assert!(store.delete(&created.id).unwrap());
        assert!(store.get_raw(&created.id).unwrap().is_none());
    }
}
