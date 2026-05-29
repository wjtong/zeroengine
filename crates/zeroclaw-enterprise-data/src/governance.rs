use crate::error::{EnterpriseDataError, Result};
use crate::ids::{
    AgentEventId, AgentId, ConversationId, ConversationMessageId, DataActivityId, DataChangeSetId,
    DataQualityResultId, DatasetId, DatasetVersionId, LineageEdgeId, TenantId, UserId,
};
use crate::types::{
    ActorType, AgentEventStatus, AgentEventType, DataActivityType, DataChangeType,
    DatasetVersionStatus, LineageRelationType, MessageType, PolicyDecision, QualitySeverity,
    QualityStatus, SenderType, TargetType,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: ConversationId,
    pub tenant_id: TenantId,
    pub title: String,
    pub business_context: Option<String>,
    pub status: String,
    pub created_by_user_id: UserId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationMessage {
    pub id: ConversationMessageId,
    pub tenant_id: TenantId,
    pub conversation_id: ConversationId,
    pub sender_type: SenderType,
    pub sender_id: String,
    pub message_type: MessageType,
    pub content_ref: String,
    pub created_at: DateTime<Utc>,
}

impl ConversationMessage {
    pub fn validate(&self) -> Result<()> {
        if self.sender_id.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "sender_id" });
        }
        if self.content_ref.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField {
                field: "content_ref",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEvent {
    pub id: AgentEventId,
    pub tenant_id: TenantId,
    pub conversation_id: ConversationId,
    pub message_id: Option<ConversationMessageId>,
    pub parent_event_id: Option<AgentEventId>,
    pub agent_id: AgentId,
    pub event_type: AgentEventType,
    pub event_summary: String,
    pub status: AgentEventStatus,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub trace_id: Option<String>,
    pub error_summary: Option<String>,
    pub metadata_json: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataActivity {
    pub id: DataActivityId,
    pub tenant_id: TenantId,
    pub conversation_id: ConversationId,
    pub message_id: Option<ConversationMessageId>,
    pub agent_event_id: Option<AgentEventId>,
    pub activity_type: DataActivityType,
    pub actor_type: ActorType,
    pub actor_id: String,
    pub target_type: TargetType,
    pub target_id: String,
    pub activity_summary: String,
    pub policy_decision: PolicyDecision,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataChangeSet {
    pub id: DataChangeSetId,
    pub tenant_id: TenantId,
    pub conversation_id: ConversationId,
    pub message_id: Option<ConversationMessageId>,
    pub agent_event_id: Option<AgentEventId>,
    pub dataset_id: DatasetId,
    pub before_version_id: Option<DatasetVersionId>,
    pub after_version_id: Option<DatasetVersionId>,
    pub change_type: DataChangeType,
    pub change_summary: String,
    pub generated_sql_ref: Option<String>,
    pub generated_code_ref: Option<String>,
    pub source_snapshot_ref: Option<String>,
    pub output_snapshot_ref: Option<String>,
    pub approval_activity_id: Option<DataActivityId>,
    pub created_at: DateTime<Utc>,
}

impl DataChangeSet {
    pub fn produces_new_version(&self) -> bool {
        self.after_version_id.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetVersion {
    pub id: DatasetVersionId,
    pub dataset_id: DatasetId,
    pub version: String,
    pub created_from_change_set_id: Option<DataChangeSetId>,
    pub schema_fingerprint: Option<String>,
    pub data_fingerprint: Option<String>,
    pub row_count: Option<u64>,
    pub document_count: Option<u64>,
    pub status: DatasetVersionStatus,
    pub created_at: DateTime<Utc>,
}

impl DatasetVersion {
    pub fn validate(&self) -> Result<()> {
        if self.version.trim().is_empty() {
            return Err(EnterpriseDataError::EmptyField { field: "version" });
        }
        if self.status == DatasetVersionStatus::Published
            && self.created_from_change_set_id.is_none()
        {
            return Err(EnterpriseDataError::PublishedVersionWithoutChangeSet);
        }
        Ok(())
    }

    pub fn is_queryable(&self) -> bool {
        self.status.is_queryable()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageEdge {
    pub id: LineageEdgeId,
    pub tenant_id: TenantId,
    pub from_asset_type: TargetType,
    pub from_asset_id: String,
    pub to_asset_type: TargetType,
    pub to_asset_id: String,
    pub relation_type: LineageRelationType,
    pub data_change_set_id: Option<DataChangeSetId>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataQualityResult {
    pub id: DataQualityResultId,
    pub tenant_id: TenantId,
    pub dataset_id: DatasetId,
    pub dataset_version_id: Option<DatasetVersionId>,
    pub rule_name: String,
    pub severity: QualitySeverity,
    pub status: QualityStatus,
    pub score: Option<f64>,
    pub failed_count: Option<u64>,
    pub sample_failures: Value,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_versions_must_have_change_set_origin() {
        let version = DatasetVersion {
            id: DatasetVersionId::new("version").unwrap(),
            dataset_id: DatasetId::new("dataset").unwrap(),
            version: "v1".into(),
            created_from_change_set_id: None,
            schema_fingerprint: None,
            data_fingerprint: None,
            row_count: Some(10),
            document_count: None,
            status: DatasetVersionStatus::Published,
            created_at: Utc::now(),
        };

        assert_eq!(
            version.validate().unwrap_err(),
            EnterpriseDataError::PublishedVersionWithoutChangeSet
        );
    }

    #[test]
    fn only_published_versions_are_queryable() {
        let published = DatasetVersionStatus::Published;
        let draft = DatasetVersionStatus::Draft;

        assert!(published.is_queryable());
        assert!(!draft.is_queryable());
    }
}
