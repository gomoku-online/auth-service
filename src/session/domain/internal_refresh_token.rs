use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use getset::Getters;
use crate::session::domain::jti::Jti;

#[derive(Getters, Debug, Clone)]
pub struct InternalRefreshToken {
    #[getset(get = "pub with_prefix")]
    jti: Jti,
    #[getset(get = "pub with_prefix")]
    issued_at: DateTime<Utc>,
    #[getset(get = "pub with_prefix")]
    expires_at: DateTime<Utc>,
}

impl InternalRefreshToken {
    pub fn new(lifetime: Duration) -> Self {
        let now = Utc::now();

        Self {
            jti: Jti::generate(),
            issued_at: now,
            expires_at: now + lifetime,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at < Utc::now()
    }
}