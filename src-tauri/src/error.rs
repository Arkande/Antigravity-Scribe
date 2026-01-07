use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScribeError {
    #[error("Items not found")]
    NotFound,
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("YAML Error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("Project file invalid: {0}")]
    ProjectInvalid(String),
}
