use crate::error::{EnterpriseDataError, Result};
use crate::ids::{
    AccessPolicyId, DataSourceConnectionId, DataSourceId, DatasetId, DatasetTableId,
    DatasetVersionId, DocumentIndexEntryId, DocumentIndexId, SourceDocumentRefId, TenantId, UserId,
};
use crate::types::{
    ConnectionStatus, DataSourceType, DatasetStatus, DatasetType, DocumentIndexStatus,
    SourceConnectorType, StorageBackend,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub id: DataSourceId,
    pub tenant_id: TenantId,
    pub name: String,
    pub source_type: DataSourceType,
    pub owner_user_id: UserId,
    pub read_only: bool,
    pub status: ConnectionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DataSource {
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "name" });
        }
        if !self.read_only {
            return Err(EnterpriseDataError::WritableDataSourceConnection);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSourceConnection {
    pub id: DataSourceConnectionId,
    pub data_source_id: DataSourceId,
    pub connector_type: SourceConnectorType,
    pub endpoint: String,
    pub auth_secret_ref: String,
    pub network_policy_id: Option<String>,
    pub config_json: Value,
    pub status: ConnectionStatus,
}

impl DataSourceConnection {
    pub fn validate(&self) -> Result<()> {
        if self.endpoint.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "endpoint" });
        }
        if self.auth_secret_ref.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField {
                field: "auth_secret_ref",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    pub id: DatasetId,
    pub tenant_id: TenantId,
    pub alias: String,
    pub name: String,
    pub description: Option<String>,
    pub dataset_type: DatasetType,
    pub owner_user_id: UserId,
    pub domain: Option<String>,
    pub visibility: String,
    pub status: DatasetStatus,
    pub active_version_id: Option<DatasetVersionId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Dataset {
    pub fn validate(&self) -> Result<()> {
        if self.alias.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "alias" });
        }
        if self.name.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "name" });
        }
        if self.visibility.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField {
                field: "visibility",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetTable {
    pub id: DatasetTableId,
    pub dataset_id: DatasetId,
    pub dataset_version_id: DatasetVersionId,
    pub table_name: String,
    pub physical_table_name: String,
    pub schema_fingerprint: String,
    pub row_count: u64,
    pub storage_backend: StorageBackend,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceDocumentRef {
    pub id: SourceDocumentRefId,
    pub tenant_id: TenantId,
    pub data_source_id: DataSourceId,
    pub uri: String,
    pub content_hash: Option<String>,
    pub mime_type: String,
    pub size_bytes: Option<u64>,
    pub last_modified_at: Option<DateTime<Utc>>,
    pub access_policy_id: Option<AccessPolicyId>,
    pub metadata_json: Value,
}

impl SourceDocumentRef {
    pub fn validate(&self) -> Result<()> {
        if self.uri.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "uri" });
        }
        if self.mime_type.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "mime_type" });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIndex {
    pub id: DocumentIndexId,
    pub dataset_id: DatasetId,
    pub dataset_version_id: DatasetVersionId,
    pub index_table_name: String,
    pub parser_profile_id: Option<String>,
    pub status: DocumentIndexStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIndexEntry {
    pub id: DocumentIndexEntryId,
    pub document_index_id: DocumentIndexId,
    pub source_document_ref_id: SourceDocumentRefId,
    pub locator: String,
    pub title: Option<String>,
    pub section_path: Option<String>,
    pub content_summary: Option<String>,
    pub keywords: Vec<String>,
    pub entities: Vec<String>,
    pub metadata_json: Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_source_requires_read_only_mode() {
        let source = DataSource {
            id: DataSourceId::new("source").unwrap(),
            tenant_id: TenantId::new("tenant").unwrap(),
            name: "CRM".into(),
            source_type: DataSourceType::Database,
            owner_user_id: UserId::new("user").unwrap(),
            read_only: false,
            status: ConnectionStatus::Draft,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        assert_eq!(
            source.validate().unwrap_err(),
            EnterpriseDataError::WritableDataSourceConnection
        );
    }

    #[test]
    fn document_refs_require_uri_and_mime_type() {
        let doc = SourceDocumentRef {
            id: SourceDocumentRefId::new("doc").unwrap(),
            tenant_id: TenantId::new("tenant").unwrap(),
            data_source_id: DataSourceId::new("source").unwrap(),
            uri: String::new(),
            content_hash: None,
            mime_type: "application/pdf".into(),
            size_bytes: None,
            last_modified_at: None,
            access_policy_id: None,
            metadata_json: Value::Null,
        };

        assert_eq!(
            doc.validate().unwrap_err(),
            EnterpriseDataError::EmptyField { field: "uri" }
        );
    }
}
