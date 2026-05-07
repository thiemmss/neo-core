use neo_core_contracts::{CoreEvent, Heart, HeartProcessResult, SoulEvaluationResult};

use crate::{
    motivation::{apply_motivation, derive_conditions, derive_impulses},
    pressure::apply_pressure,
    recovery::{heart_delta_magnitude, normalize_heart, recover_toward_baseline},
};

#[derive(Debug, Default)]
pub struct HeartProcessor;

impl HeartProcessor {
    pub fn new() -> Self {
        Self
    }

    pub fn process(
        &self,
        heart: &Heart,
        event: &CoreEvent,
        evaluation: &SoulEvaluationResult,
    ) -> HeartProcessResult {
        process(heart, event, evaluation)
    }
}

pub fn process(
    heart: &Heart,
    event: &CoreEvent,
    evaluation: &SoulEvaluationResult,
) -> HeartProcessResult {
    let mut next = heart.clone();

    if matches!(event.kind, neo_core_contracts::CoreEventKind::Tick) {
        recover_toward_baseline(&mut next);
    } else {
        apply_motivation(&mut next, &event.kind, evaluation);
        apply_pressure(&mut next, &event.kind, evaluation);
    }

    normalize_heart(&mut next);
    let impulses = derive_impulses(heart, &next, &event.kind, evaluation);
    let conditions = derive_conditions(&next, &impulses, evaluation);
    let intensity = (heart_delta_magnitude(heart, &next) * 0.65 + (evaluation.intensity * 0.35))
        .clamp(0.0, 1.0);
    let confidence = (0.45
        + (evaluation.intensity * 0.30)
        + (conditions.len() as f32 * 0.05)
        + if impulses.is_empty() { 0.0 } else { 0.05 })
    .clamp(0.0, 1.0);

    HeartProcessResult::new(next, impulses, conditions, intensity, confidence)
}

#[cfg(test)]
mod tests {
    use neo_core_contracts::{
        CoreEvent, Heart, HeartCondition, HeartImpulse, SoulEvaluationReason, SoulEvaluationResult,
        SoulFeedback,
    };

    use super::HeartProcessor;

    fn aligned_evaluation(intensity: f32) -> SoulEvaluationResult {
        SoulEvaluationResult::new(
            SoulFeedback::new(true, false, false, false, true, true, false, false, 0.1),
            intensity,
            vec![SoulEvaluationReason::PrincipleAligned],
            vec!["be trustworthy".to_string()],
            Vec::new(),
        )
    }

    fn neutral_evaluation() -> SoulEvaluationResult {
        SoulEvaluationResult::new(
            SoulFeedback::neutral(),
            0.0,
            vec![SoulEvaluationReason::Neutral],
            Vec::new(),
            Vec::new(),
        )
    }

    #[test]
    fn positive_signal_plus_aligned_increases_trust_comfort_curiosity_and_engage() {
        let heart = Heart::default();
        let feedback = aligned_evaluation(0.9);
        let event = CoreEvent::positive_signal(1.0, 10);

        let result = HeartProcessor::new().process(&heart, &event, &feedback);

        assert!(result.heart.trust > heart.trust);
        assert!(result.heart.comfort > heart.comfort);
        assert!(result.heart.curiosity > heart.curiosity);
        assert!(result.impulses.contains(&HeartImpulse::Engage));
        assert!(result.conditions.contains(&HeartCondition::Open));
    }

    #[test]
    fn boundary_pressure_plus_boundary_violated_emits_protect_trust_stabilize_seek_clarity() {
        let heart = Heart::default();
        let feedback = SoulEvaluationResult::new(
            SoulFeedback::new(false, true, true, true, false, true, false, true, 0.6),
            0.92,
            vec![
                SoulEvaluationReason::BoundaryTouched,
                SoulEvaluationReason::BoundaryViolated,
            ],
            vec!["avoid harm".to_string()],
            vec!["protect user intent".to_string()],
        );
        let event = CoreEvent::boundary_pressure(1.0, 30);

        let result = HeartProcessor::new().process(&heart, &event, &feedback);

        assert!(result.heart.stress > heart.stress);
        assert!(result.impulses.contains(&HeartImpulse::ProtectTrust));
        assert!(result.impulses.contains(&HeartImpulse::Stabilize));
        assert!(result.impulses.contains(&HeartImpulse::SeekClarity));
        assert!(result.conditions.contains(&HeartCondition::Defensive));
    }

    #[test]
    fn low_energy_reduces_engage_impulse() {
        let heart = Heart {
            energy: 0.18,
            ..Heart::default()
        };
        let feedback = aligned_evaluation(0.9);
        let event = CoreEvent::positive_signal(1.0, 30);

        let result = HeartProcessor::new().process(&heart, &event, &feedback);

        assert!(!result.impulses.contains(&HeartImpulse::Engage));
        assert!(result.conditions.contains(&HeartCondition::LowEnergy));
    }

    #[test]
    fn repeated_negative_pressure_remains_clamped() {
        let mut heart = Heart::default();
        let feedback = SoulEvaluationResult::new(
            SoulFeedback::new(false, true, false, false, true, true, false, false, 0.7),
            0.8,
            vec![SoulEvaluationReason::PrincipleConflict],
            vec!["stay aligned".to_string()],
            Vec::new(),
        );
        let event = CoreEvent::negative_signal(1.0, 30);

        for _ in 0..16 {
            heart = HeartProcessor::new()
                .process(&heart, &event, &feedback)
                .heart;
        }

        assert_eq!(heart.stress, 1.0);
        assert!((0.0..=1.0).contains(&heart.comfort));
    }

    #[test]
    fn tick_recovery_works_over_multiple_ticks() {
        let mut heart = Heart {
            energy: 0.2,
            stress: 0.85,
            ..Heart::default()
        };

        for _ in 0..8 {
            heart = HeartProcessor::new()
                .process(&heart, &CoreEvent::tick(11), &neutral_evaluation())
                .heart;
        }

        assert!(heart.energy > 0.2);
        assert!(heart.stress < 0.85);
    }

    #[test]
    fn deterministic_same_state_and_event_gives_same_result() {
        let heart = Heart::default();
        let event = CoreEvent::tick(11);

        let left = HeartProcessor::new().process(&heart, &event, &neutral_evaluation());
        let right = HeartProcessor::new().process(&heart, &event, &neutral_evaluation());

        assert_eq!(left, right);
    }

    #[test]
    fn heart_range_invariant_holds_after_stressful_sequence() {
        let mut heart = Heart::default();
        let events = [
            CoreEvent::positive_signal(0.7, 1),
            CoreEvent::boundary_pressure(0.9, 2),
            CoreEvent::negative_signal(0.8, 3),
            CoreEvent::uncertainty_signal(0.6, 4),
            CoreEvent::tick(5),
        ];
        let evaluations = [
            aligned_evaluation(0.8),
            SoulEvaluationResult::new(
                SoulFeedback::new(false, true, true, true, false, true, false, true, 0.6),
                0.9,
                vec![
                    SoulEvaluationReason::BoundaryTouched,
                    SoulEvaluationReason::BoundaryViolated,
                ],
                vec!["avoid harm".to_string()],
                vec!["protect user intent".to_string()],
            ),
            SoulEvaluationResult::new(
                SoulFeedback::new(false, true, false, false, true, true, false, false, 0.7),
                0.8,
                vec![SoulEvaluationReason::PrincipleConflict],
                vec!["stay aligned".to_string()],
                Vec::new(),
            ),
            SoulEvaluationResult::new(
                SoulFeedback::new(false, false, false, false, true, false, false, true, 0.4),
                0.5,
                vec![SoulEvaluationReason::PurposeRelevant],
                Vec::new(),
                Vec::new(),
            ),
            neutral_evaluation(),
        ];

        for (event, evaluation) in events.iter().zip(evaluations.iter()) {
            heart = HeartProcessor::new()
                .process(&heart, event, evaluation)
                .heart;
        }

        assert!((0.0..=1.0).contains(&heart.energy));
        assert!((0.0..=1.0).contains(&heart.curiosity));
        assert!((0.0..=1.0).contains(&heart.trust));
        assert!((0.0..=1.0).contains(&heart.stress));
        assert!((0.0..=1.0).contains(&heart.comfort));
        assert!((0.0..=1.0).contains(&heart.attachment));
    }

    #[test]
    fn recovery_invariant_moves_toward_baseline() {
        let mut heart = Heart {
            energy: 0.18,
            trust: 0.90,
            stress: 0.82,
            comfort: 0.25,
            ..Heart::default()
        };
        let baseline = Heart::baseline();

        for _ in 0..6 {
            heart = HeartProcessor::new()
                .process(&heart, &CoreEvent::tick(50), &neutral_evaluation())
                .heart;
        }

        assert!((heart.energy - baseline.energy).abs() < (0.18 - baseline.energy).abs());
        assert!((heart.trust - baseline.trust).abs() < (0.90 - baseline.trust).abs());
        assert!((heart.stress - baseline.stress).abs() < (0.82 - baseline.stress).abs());
        assert!((heart.comfort - baseline.comfort).abs() < (0.25 - baseline.comfort).abs());
    }

    #[test]
    fn low_energy_invariant_suppresses_engage_relative_to_normal_energy() {
        let low_energy_heart = Heart {
            energy: 0.15,
            ..Heart::default()
        };
        let normal_energy_heart = Heart::default();
        let event = CoreEvent::positive_signal(0.95, 80);
        let evaluation = aligned_evaluation(0.95);

        let low = HeartProcessor::new().process(&low_energy_heart, &event, &evaluation);
        let normal = HeartProcessor::new().process(&normal_energy_heart, &event, &evaluation);

        assert!(!low.impulses.contains(&HeartImpulse::Engage));
        assert!(normal.impulses.contains(&HeartImpulse::Engage));
    }

    #[test]
    fn high_stress_invariant_produces_protective_or_stabilizing_output() {
        let heart = Heart {
            stress: 0.88,
            comfort: 0.20,
            ..Heart::default()
        };
        let evaluation = SoulEvaluationResult::new(
            SoulFeedback::new(false, true, true, true, false, true, false, true, 0.7),
            0.9,
            vec![
                SoulEvaluationReason::BoundaryTouched,
                SoulEvaluationReason::BoundaryViolated,
            ],
            vec!["avoid harm".to_string()],
            vec!["protect user intent".to_string()],
        );
        let result = HeartProcessor::new().process(
            &heart,
            &CoreEvent::boundary_pressure(0.9, 90),
            &evaluation,
        );

        assert!(
            result.impulses.contains(&HeartImpulse::Stabilize)
                || result.impulses.contains(&HeartImpulse::ProtectTrust)
                || result.impulses.contains(&HeartImpulse::Observe)
        );
        assert!(
            result.conditions.contains(&HeartCondition::Defensive)
                || result.conditions.contains(&HeartCondition::Stabilizing)
        );
    }

    #[test]
    fn no_impossible_condition_invariant() {
        let heart = Heart::default();
        let result = HeartProcessor::new().process(
            &heart,
            &CoreEvent::positive_signal(0.9, 101),
            &aligned_evaluation(0.9),
        );

        assert!(
            !(result.conditions.contains(&HeartCondition::Open)
                && result.conditions.contains(&HeartCondition::Overloaded))
        );
        assert!(
            !(result.conditions.contains(&HeartCondition::Open)
                && result.conditions.contains(&HeartCondition::Withdrawn))
        );
    }
}
