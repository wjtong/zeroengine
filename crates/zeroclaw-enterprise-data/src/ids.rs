use crate::error::{EnterpriseDataError, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self> {
                let value = value.into();
                if value.trim().is_empty() {
                    return Err(EnterpriseDataError::EmptyField {
                        field: stringify!($name),
                    });
                }
                Ok(Self(value))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn into_string(self) -> String {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl TryFrom<String> for $name {
            type Error = EnterpriseDataError;

            fn try_from(value: String) -> Result<Self> {
                Self::new(value)
            }
        }

        impl TryFrom<&str> for $name {
            type Error = EnterpriseDataError;

            fn try_from(value: &str) -> Result<Self> {
                Self::new(value)
            }
        }
    };
}

id_type!(TenantId);
id_type!(UserId);
id_type!(AgentId);
id_type!(DataSourceId);
id_type!(DataSourceConnectionId);
id_type!(DatasetId);
id_type!(DatasetVersionId);
id_type!(DatasetTableId);
id_type!(SourceDocumentRefId);
id_type!(DocumentIndexId);
id_type!(DocumentIndexEntryId);
id_type!(AccessPolicyId);
id_type!(ConversationId);
id_type!(ConversationMessageId);
id_type!(AgentEventId);
id_type!(DataActivityId);
id_type!(DataChangeSetId);
id_type!(LineageEdgeId);
id_type!(DataQualityResultId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_reject_empty_values() {
        assert_eq!(
            TenantId::new("  ").unwrap_err(),
            EnterpriseDataError::EmptyField { field: "TenantId" }
        );
    }

    #[test]
    fn ids_round_trip_as_strings() {
        let id = DatasetId::new("dataset-1").unwrap();
        assert_eq!(id.as_str(), "dataset-1");
        assert_eq!(id.to_string(), "dataset-1");
    }
}
