use crate::shared::application::port::outbound::uow::unit_of_work_error::UnitOfWorkError;
use async_trait::async_trait;
use getset::Getters;
use thiserror::Error;

#[async_trait]
pub trait LoginUseCase: Send + Sync {
    async fn login(&self, command: LoginCommand) -> Result<LoginResultDto, LoginError>;
}

#[derive(Debug, Getters)]
pub struct LoginCommand {
    #[getset(get = "pub with_prefix")]
    code: String,
    #[getset(get = "pub with_prefix")]
    verifier: String,
}

impl LoginCommand {
    pub fn new(code: String, verifier: String) -> Self {
        Self { code, verifier }
    }
}

#[derive(Debug, Getters)]
pub struct LoginResultDto {
    #[getset(get = "pub with_prefix")]
    access_token: String,
    #[getset(get = "pub with_prefix")]
    refresh_token: String,
}

impl LoginResultDto {
    pub fn new(access_token: String, refresh_token: String) -> Self {
        Self {
            access_token,
            refresh_token,
        }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum LoginError {
    #[error("외부 인증 공급자로부터 받은 인증 정보가 유효하지 않습니다")]
    InvalidGrant,
    #[error("예기치 못한 에러가 발생하였습니다: {0}")]
    Unknown(String),
}

impl From<UnitOfWorkError> for LoginError {
    fn from(value: UnitOfWorkError) -> Self {
        LoginError::Unknown(value.to_string())
    }
}
