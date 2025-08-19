use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jti(Uuid);

impl Jti {
    pub fn new(jti: Uuid) -> Self {
        Self(jti)
    }
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    pub fn get_value(&self) -> &Uuid {
        &self.0
    }
}
