use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoomError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    InvalidConfig(#[from] toml::de::Error),
}

pub type Result<T> = std::result::Result<T, LoomError>;
