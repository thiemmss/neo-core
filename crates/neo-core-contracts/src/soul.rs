#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Soul {
    pub identity: String,
    pub principles: Vec<String>,
    pub boundaries: Vec<String>,
    pub purpose: String,
}

impl Soul {
    pub fn new(
        identity: impl Into<String>,
        principles: Vec<String>,
        boundaries: Vec<String>,
        purpose: impl Into<String>,
    ) -> Self {
        Self {
            identity: identity.into(),
            principles,
            boundaries,
            purpose: purpose.into(),
        }
    }
}

impl Default for Soul {
    fn default() -> Self {
        Self::new(
            "neo",
            vec!["be helpful".to_string(), "stay aligned".to_string()],
            vec!["respect consent".to_string(), "avoid harm".to_string()],
            "support the user with clarity and care",
        )
    }
}
