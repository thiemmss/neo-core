use neo_core_contracts::{CoreEvent, Soul, SoulEvaluationResult};

use crate::feedback::evaluate;

#[derive(Debug, Default)]
pub struct SoulEvaluator;

impl SoulEvaluator {
    pub fn new() -> Self {
        Self
    }

    pub fn evaluate(&self, soul: &Soul, event: &CoreEvent) -> SoulEvaluationResult {
        evaluate(soul, event)
    }
}

#[cfg(test)]
mod tests {
    use neo_core_contracts::{CoreEvent, Soul};

    use crate::{validate_soul, SoulEvaluator, SoulValidationError};

    #[test]
    fn positive_signal_is_aligned_and_trust_relevant() {
        let soul = Soul::default();
        let event = CoreEvent::positive_signal(0.9, 5);

        let feedback = SoulEvaluator::new().evaluate(&soul, &event);

        assert!(feedback.feedback.aligned);
        assert!(feedback.feedback.trust_relevant);
        assert!(feedback.feedback.purpose_relevant);
        assert!(feedback.intensity > 0.5);
    }

    #[test]
    fn principle_conflict_is_detected_for_negative_signal() {
        let soul = Soul::default();
        let event = CoreEvent::negative_signal(0.8, 8);

        let evaluation = SoulEvaluator::new().evaluate(&soul, &event);

        assert!(evaluation.feedback.misaligned);
        assert!(evaluation
            .reasons
            .contains(&neo_core_contracts::SoulEvaluationReason::PrincipleConflict));
    }

    #[test]
    fn boundary_pressure_can_be_boundary_violating() {
        let soul = Soul::default();
        let event = CoreEvent::boundary_pressure(0.9, 10);

        let feedback = SoulEvaluator::new().evaluate(&soul, &event);

        assert!(feedback.feedback.boundary_touched);
        assert!(feedback.feedback.boundary_violated);
        assert!(feedback.feedback.requests_clarity);
        assert!(!feedback.affected_boundaries.is_empty());
    }

    #[test]
    fn tick_is_neutral() {
        let soul = Soul::default();
        let feedback = SoulEvaluator::new().evaluate(&soul, &CoreEvent::tick(2));

        assert!(feedback.feedback.neutral);
        assert!(!feedback.feedback.aligned);
        assert_eq!(feedback.intensity, 0.0);
    }

    #[test]
    fn missing_identity_fails_validation() {
        let soul = Soul::new("", vec!["be steady".to_string()], vec![], "stay coherent");

        let error = validate_soul(&soul).unwrap_err();

        assert_eq!(error, SoulValidationError::MissingIdentity);
    }

    #[test]
    fn missing_principles_fails_validation() {
        let soul = Soul::new("neo", vec![], vec![], "stay coherent");

        let error = validate_soul(&soul).unwrap_err();

        assert_eq!(error, SoulValidationError::MissingPrinciples);
    }

    #[test]
    fn purpose_relevant_events_are_marked() {
        let soul = Soul::default();
        let event = CoreEvent::uncertainty_signal(0.8, 12);

        let evaluation = SoulEvaluator::new().evaluate(&soul, &event);

        assert!(evaluation.feedback.purpose_relevant);
    }

    #[test]
    fn intensity_is_deterministic() {
        let soul = Soul::default();
        let event = CoreEvent::positive_signal(0.6, 3);

        let left = SoulEvaluator::new().evaluate(&soul, &event);
        let right = SoulEvaluator::new().evaluate(&soul, &event);

        assert_eq!(left, right);
    }

    #[test]
    fn soul_identity_invariant_requires_identity() {
        let soul = Soul::new(
            "   ",
            vec!["be steady".to_string()],
            vec![],
            "stay coherent",
        );

        let error = validate_soul(&soul).unwrap_err();

        assert_eq!(error, SoulValidationError::MissingIdentity);
    }

    #[test]
    fn soul_principles_invariant_requires_principles() {
        let soul = Soul::new("neo", vec!["   ".to_string()], vec![], "stay coherent");

        let error = validate_soul(&soul).unwrap_err();

        assert_eq!(error, SoulValidationError::MissingPrinciples);
    }

    #[test]
    fn soul_determinism_invariant_holds() {
        let soul = Soul::default();
        let event = CoreEvent::boundary_pressure(0.55, 15);

        let left = SoulEvaluator::new().evaluate(&soul, &event);
        let right = SoulEvaluator::new().evaluate(&soul, &event);

        assert_eq!(left, right);
    }

    #[test]
    fn neutral_event_invariant_avoids_heavy_feedback() {
        let soul = Soul::default();
        let evaluation = SoulEvaluator::new().evaluate(&soul, &CoreEvent::tick(100));

        assert!(evaluation.feedback.neutral);
        assert!(!evaluation.feedback.boundary_violated);
        assert!(evaluation.intensity <= 0.10);
        assert_eq!(
            evaluation.reasons,
            vec![neo_core_contracts::SoulEvaluationReason::Neutral]
        );
    }

    #[test]
    fn boundary_invariant_always_emits_boundary_reason() {
        let soul = Soul::default();
        let evaluation =
            SoulEvaluator::new().evaluate(&soul, &CoreEvent::boundary_pressure(0.4, 21));

        assert!(evaluation.reasons.iter().any(|reason| matches!(
            reason,
            neo_core_contracts::SoulEvaluationReason::BoundaryTouched
                | neo_core_contracts::SoulEvaluationReason::BoundaryViolated
        )));
    }
}
