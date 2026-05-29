use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceType {
    Database,
    ObjectStorage,
    FileStore,
    Saas,
    Stream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceConnectorType {
    Postgres,
    Mysql,
    SqlServer,
    Oracle,
    Snowflake,
    ClickHouse,
    S3,
    Minio,
    AzureBlob,
    Gcs,
    Sftp,
    Smb,
    LocalMount,
    SharePoint,
    GoogleDrive,
    Confluence,
    Jira,
    Salesforce,
    Kafka,
    Pulsar,
    Nats,
    Kinesis,
    Webhook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Draft,
    Testing,
    Healthy,
    Degraded,
    Failed,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatasetType {
    Structured,
    DocumentIndex,
    StreamMaterialization,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatasetStatus {
    Draft,
    Active,
    Deprecated,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageBackend {
    Postgresql,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentIndexStatus {
    Building,
    Active,
    Stale,
    Failed,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SenderType {
    User,
    Agent,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    Text,
    ToolResult,
    Approval,
    SystemNotice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentEventStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Denied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentEventType {
    IntentInterpreted,
    SourceMetadataRead,
    SourceSampleRead,
    DatasetQuery,
    DocumentIndexLookup,
    DataTransformGenerated,
    DataChangeApplied,
    QualityCheck,
    LineageRecorded,
    ApprovalRequested,
    ApprovalGranted,
    ApprovalRejected,
    AgentDelegated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorType {
    User,
    Agent,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetType {
    DataSource,
    Dataset,
    DatasetVersion,
    DocumentIndex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataActivityType {
    InspectSource,
    SampleSource,
    CreateDataset,
    ModifyDataset,
    RefreshDataset,
    IndexDocuments,
    QueryDataset,
    ValidateDataset,
    PublishDatasetVersion,
    RollbackDatasetVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyDecision {
    Allowed,
    Denied,
    Masked,
    ApprovalRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataChangeType {
    CreateDataset,
    AppendRows,
    ReplaceRows,
    TransformDataset,
    RefreshDataset,
    IndexDocuments,
    RepairSchema,
    RollbackVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatasetVersionStatus {
    Draft,
    Validating,
    Published,
    Quarantined,
    Retired,
    RolledBack,
}

impl DatasetVersionStatus {
    pub fn is_queryable(self) -> bool {
        matches!(self, Self::Published)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineageRelationType {
    ExtractedFrom,
    TransformedInto,
    IndexedFrom,
    JoinedWith,
    AggregatedFrom,
    DerivedFrom,
    UsedByAgent,
    UsedInDecision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualitySeverity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityStatus {
    Passed,
    Warning,
    Failed,
    Skipped,
}
