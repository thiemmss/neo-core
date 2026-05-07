use crate::SoulFeedback;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoulEvaluationReason {
    IdentityRelevant,
    PrincipleAligned,
    PrincipleConflict,
    BoundaryTouched,
    BoundaryViolated,
    PurposeRelevant,
    TrustRelevant,
    Neutral,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SoulEvaluationResult {
    pub feedback: SoulFeedback,
    pub intensity: f32,
    pub reasons: Vec<SoulEvaluationReason>,
    pub affected_principles: Vec<String>,
    pub affected_boundaries: Vec<String>,
}

impl SoulEvaluationResult {
    pub fn new(
        feedback: SoulFeedback,
        intensity: f32,
        reasons: Vec<SoulEvaluationReason>,
        affected_principles: Vec<String>,
        affected_boundaries: Vec<String>,
    ) -> Self {
        Self {
            feedback,
            intensity,
            reasons,
            affected_principles,
            affected_boundaries,
        }
    }
}
