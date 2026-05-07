use crate::{Heart, Soul};

#[derive(Debug, Clone, PartialEq)]
pub struct CoreState {
    pub soul: Soul,
    pub heart: Heart,
    pub version: u32,
    pub created_at: u64,
    pub updated_at: u64,
}

impl CoreState {
    pub fn new(soul: Soul, heart: Heart, version: u32, created_at: u64, updated_at: u64) -> Self {
        Self {
            soul,
            heart,
            version,
            created_at,
            updated_at,
        }
    }
}

impl Default for CoreState {
    fn default() -> Self {
        Self::new(Soul::default(), Heart::default(), 1, 0, 0)
    }
}
