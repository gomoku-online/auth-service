use async_trait::async_trait;
use getset::Getters;
use thiserror::Error;
use crate::session::domain::jti::Jti;
use crate::shared::application::port::outbound::uow::unit_of_work_error::UnitOfWorkError;

#[async_trait]
pub trait RefreshUseCase: Send + Sync {
    async fn refresh(&self, command: RefreshCommand) -> Result<RefreshResultDto, RefreshError>;
}

#[derive(Debug, Getters)]
pub struct RefreshCommand {
    #[getset(get = "pub with_prefix")]
    jti: Jti
}

impl RefreshCommand {
    pub fn new(jti: Jti) -> Self {
        Self { jti }
    }
}

#[derive(Debug, Getters)]
pub struct RefreshResultDto {
    #[getset(get = "pub with_prefix")]
    access_token: String,
}

impl RefreshResultDto {
    pub fn new(access_token: String) -> Self {
        Self { access_token }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum RefreshError {
    #[error("유효하지 않은 토큰입니다. 다시 로그인해주세요.")]
    InvalidToken,
    #[error("예기치 못한 에러가 발생하였습니다: {0}")]
    Unknown(String),
}

impl From<UnitOfWorkError> for RefreshError {
    fn from(value: UnitOfWorkError) -> Self {
        RefreshError::Unknown(value.to_string())
    }
}


