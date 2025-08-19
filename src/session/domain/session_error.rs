use thiserror::Error;

#[derive(Error, Debug)]
pub enum SessionError {
    #[error("유효하지 않은 토큰: 제공된 리프레시 토큰이 유효하지 않거나 만료되었습니다.")]
    InvalidToken,
}