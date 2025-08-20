use crate::session::domain::jti::Jti;
use async_trait::async_trait;
use getset::Getters;
use thiserror::Error;

#[async_trait]
pub trait LogoutUseCase: Send + Sync {
    async fn logout(&self, command: LogoutCommand) -> Result<(), LogoutError>;
}

#[derive(Debug, Getters)]
pub struct LogoutCommand {
    #[getset(get = "pub with_prefix")]
    jti: Jti,
}

impl LogoutCommand {
    pub fn new(jti: Jti) -> Self {
        Self { jti }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum LogoutError {
    #[error("예기치 못한 에러가 발생하였습니다: {0}")]
    Unknown(String),
}
