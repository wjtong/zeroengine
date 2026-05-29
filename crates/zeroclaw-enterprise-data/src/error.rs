use thiserror::Error;

pub type Result<T> = std::result::Result<T, EnterpriseDataError>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EnterpriseDataError {
    #[error("{field} must not be empty")]
    EmptyField { field: &'static str },
    #[error("data source connections must be read-only")]
    WritableDataSourceConnection,
    #[error("a published dataset version must be created from a data change set")]
    PublishedVersionWithoutChangeSet,
}
