#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalSessionToken(String);

impl ExternalSessionToken {
    pub fn new(sub: String) -> Self { Self(sub) }
    
    pub fn get_value(&self) -> &str { &self.0 }
}