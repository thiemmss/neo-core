use crate::{Heart, HeartCondition, HeartImpulse};

#[derive(Debug, Clone, PartialEq)]
pub struct HeartProcessResult {
    pub heart: Heart,
    pub impulses: Vec<HeartImpulse>,
    pub conditions: Vec<HeartCondition>,
    pub intensity: f32,
    pub confidence: f32,
}

impl HeartProcessResult {
    pub fn new(
        heart: Heart,
        impulses: Vec<HeartImpulse>,
        conditions: Vec<HeartCondition>,
        intensity: f32,
        confidence: f32,
    ) -> Self {
        Self {
            heart,
            impulses,
            conditions,
            intensity,
            confidence,
        }
    }
}
