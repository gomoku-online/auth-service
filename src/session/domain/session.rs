use chrono::Duration;
use getset::Getters;
use shared_kernel::value_object::user_id::UserId;
use crate::session::domain::external_session_token::ExternalSessionToken;
use crate::session::domain::external_user_subject::ExternalUserSubject;
use crate::session::domain::internal_refresh_token::InternalRefreshToken;
use crate::session::domain::jti::Jti;
use crate::session::domain::session_error::SessionError;

#[derive(Getters, Debug, Clone)]
pub struct Session {
    #[getset(get = "pub with_prefix")]
    user_id: UserId,
    #[getset(get = "pub with_prefix")]
    external_user_subject: ExternalUserSubject,
    #[getset(get = "pub with_prefix")]
    external_session_token: ExternalSessionToken,
    #[getset(get = "pub with_prefix")]
    active_refresh_token: InternalRefreshToken,
}

impl Session {
    pub fn start_new(
        user_id: UserId,
        subject: ExternalUserSubject,
        token: ExternalSessionToken,
        lifetime: Duration,
    ) -> Self {
        Self {
            user_id,
            external_user_subject: subject,
            external_session_token: token,
            active_refresh_token: InternalRefreshToken::new(lifetime),
        }
    }

    pub fn reissue(&mut self, lifetime: Duration) {
        self.active_refresh_token = InternalRefreshToken::new(lifetime);
    }

    pub fn validate_refresh_token(&self, jti: &Jti) -> Result<(), SessionError> {
        if self.active_refresh_token.get_jti() != jti {
            return Err(SessionError::InvalidToken);
        }

        if self.active_refresh_token.is_expired() {
            return Err(SessionError::InvalidToken);
        }
        
        Ok(())
    }
}