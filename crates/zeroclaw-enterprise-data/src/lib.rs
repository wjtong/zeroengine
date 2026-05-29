//! Enterprise data governance domain models.
//!
//! This crate owns the in-code object shapes for ZeroClaw's chat-native
//! enterprise data platform. It intentionally contains no connector, database,
//! gateway, or runtime implementation. Those layers should resolve these
//! domain objects from their canonical stores instead of keeping parallel
//! long-lived copies.

pub mod assets;
pub mod error;
pub mod governance;
pub mod ids;
pub mod types;

pub use assets::{
    DataSource, DataSourceConnection, Dataset, DatasetTable, DocumentIndex, DocumentIndexEntry,
    SourceDocumentRef,
};
pub use error::{EnterpriseDataError, Result};
pub use governance::{
    AgentEvent, Conversation, ConversationMessage, DataActivity, DataChangeSet, DataQualityResult,
    DatasetVersion, LineageEdge,
};
pub use ids::{
    AccessPolicyId, AgentEventId, AgentId, ConversationId, ConversationMessageId, DataActivityId,
    DataChangeSetId, DataQualityResultId, DataSourceConnectionId, DataSourceId, DatasetId,
    DatasetTableId, DatasetVersionId, DocumentIndexEntryId, DocumentIndexId, LineageEdgeId,
    SourceDocumentRefId, TenantId, UserId,
};
pub use types::{
    ActorType, AgentEventStatus, AgentEventType, ConnectionStatus, DataActivityType,
    DataChangeType, DataSourceType, DatasetStatus, DatasetType, DatasetVersionStatus,
    DocumentIndexStatus, LineageRelationType, MessageType, PolicyDecision, QualitySeverity,
    QualityStatus, SenderType, SourceConnectorType, StorageBackend, TargetType,
};
