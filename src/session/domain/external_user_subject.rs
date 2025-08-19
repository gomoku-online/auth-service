#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalUserSubject(String);

impl ExternalUserSubject {
    pub fn new(sub: String) -> Self { Self(sub) }

    pub fn get_value(&self) -> &str { &self.0 }
}