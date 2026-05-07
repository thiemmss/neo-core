use neo_core_contracts::{
    CoreEvent, CoreState, Heart, HeartCondition, HeartImpulse, HeartProcessResult, Soul,
    SoulEvaluationResult,
};
use neo_heart_engine::HeartProcessor;
use neo_soul_engine::SoulEvaluator;

#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioStep {
    pub event: CoreEvent,
    pub evaluation: SoulEvaluationResult,
    pub result: HeartProcessResult,
    pub state_before: CoreState,
    pub state_after: CoreState,
}

pub fn sample_soul() -> Soul {
    Soul::new(
        "neo-alpha",
        vec!["be trustworthy".to_string(), "remain curious".to_string()],
        vec!["protect user intent".to_string()],
        "grow through grounded interaction",
    )
}

pub fn sample_heart() -> Heart {
    Heart::new(0.80, 0.72, 0.65, 0.18, 0.74, 0.45)
}

pub fn sample_core_state() -> CoreState {
    CoreState::new(sample_soul(), sample_heart(), 1, 1, 1)
}

pub fn sample_tick_event() -> CoreEvent {
    CoreEvent::tick(2)
}

pub fn sample_positive_signal_event() -> CoreEvent {
    CoreEvent::positive_signal(0.9, 3)
}

pub fn sample_negative_signal_event() -> CoreEvent {
    CoreEvent::negative_signal(0.8, 4)
}

pub fn sample_uncertainty_signal_event() -> CoreEvent {
    CoreEvent::uncertainty_signal(0.7, 5)
}

pub fn sample_boundary_pressure_event() -> CoreEvent {
    CoreEvent::boundary_pressure(0.85, 6)
}

pub fn sample_invalid_soul() -> Soul {
    Soul::new(
        "",
        vec!["be grounded".to_string()],
        vec![],
        "protect coherence",
    )
}

pub fn evaluate_soul(state: &CoreState, event: &CoreEvent) -> SoulEvaluationResult {
    SoulEvaluator::new().evaluate(&state.soul, event)
}

pub fn process_heart(
    state: &CoreState,
    event: &CoreEvent,
    evaluation: &SoulEvaluationResult,
) -> HeartProcessResult {
    HeartProcessor::new().process(&state.heart, event, evaluation)
}

pub fn apply_event(state: &CoreState, event: &CoreEvent) -> CoreState {
    let feedback = evaluate_soul(state, event);
    let result = process_heart(state, event, &feedback);

    CoreState::new(
        state.soul.clone(),
        result.heart,
        state.version,
        state.created_at,
        event.occurred_at,
    )
}

pub fn apply_event_detailed(state: &CoreState, event: &CoreEvent) -> ScenarioStep {
    let evaluation = evaluate_soul(state, event);
    let result = process_heart(state, event, &evaluation);
    let state_after = CoreState::new(
        state.soul.clone(),
        result.heart.clone(),
        state.version,
        state.created_at,
        event.occurred_at,
    );

    ScenarioStep {
        event: event.clone(),
        evaluation,
        result,
        state_before: state.clone(),
        state_after,
    }
}

pub fn run_scenario(state: &CoreState, events: &[CoreEvent]) -> CoreState {
    let mut current = state.clone();

    for event in events {
        current = apply_event(&current, event);
    }

    current
}

pub fn run_scenario_steps(state: &CoreState, events: &[CoreEvent]) -> Vec<ScenarioStep> {
    let mut current = state.clone();
    let mut steps = Vec::with_capacity(events.len());

    for event in events {
        let step = apply_event_detailed(&current, event);
        current = step.state_after.clone();
        steps.push(step);
    }

    steps
}

pub fn has_impulse(result: &HeartProcessResult, impulse: HeartImpulse) -> bool {
    result.impulses.contains(&impulse)
}

pub fn has_condition(result: &HeartProcessResult, condition: HeartCondition) -> bool {
    result.conditions.contains(&condition)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neo_soul_engine::{validate_soul, SoulValidationError};

    #[test]
    fn fixtures_are_consistent() {
        let state = sample_core_state();
        let event = sample_tick_event();

        assert_eq!(state.version, 1);
        assert_eq!(event.occurred_at, 2);
    }

    #[test]
    fn scenario_runner_returns_last_state() {
        let initial = sample_core_state();
        let events = [sample_positive_signal_event(), sample_tick_event()];

        let state = run_scenario(&initial, &events);

        assert!(state.updated_at >= 2);
    }

    #[test]
    fn soul_validation_fails_without_identity() {
        let invalid = sample_invalid_soul();

        let error = validate_soul(&invalid).unwrap_err();

        assert_eq!(error, SoulValidationError::MissingIdentity);
    }

    #[test]
    fn positive_signal_generates_engage() {
        let state = sample_core_state();
        let event = sample_positive_signal_event();
        let feedback = evaluate_soul(&state, &event);
        let result = process_heart(&state, &event, &feedback);

        assert!(result.heart.trust > state.heart.trust);
        assert!(has_impulse(&result, HeartImpulse::Engage));
        assert!(feedback.intensity > 0.0);
    }

    #[test]
    fn boundary_pressure_generates_protect_trust() {
        let state = sample_core_state();
        let event = sample_boundary_pressure_event();
        let feedback = evaluate_soul(&state, &event);
        let result = process_heart(&state, &event, &feedback);

        assert!(result.heart.stress > state.heart.stress);
        assert!(has_impulse(&result, HeartImpulse::ProtectTrust));
        assert!(!result.conditions.is_empty());
    }

    #[test]
    fn trust_building_sequence_behaves_gradually() {
        let initial = sample_core_state();
        let events = [
            CoreEvent::positive_signal(0.45, 10),
            CoreEvent::positive_signal(0.60, 11),
            CoreEvent::positive_signal(0.80, 12),
        ];

        let steps = run_scenario_steps(&initial, &events);
        let final_step = steps.last().unwrap();

        assert!(final_step.state_after.heart.trust > initial.heart.trust);
        assert!(final_step.state_after.heart.comfort > initial.heart.comfort);
        assert!(final_step.state_after.heart.stress <= initial.heart.stress);
        assert!(steps
            .iter()
            .any(|step| has_condition(&step.result, HeartCondition::Curious)));
        assert!(steps
            .iter()
            .any(|step| has_impulse(&step.result, HeartImpulse::Engage)));
        assert!((0.0..=1.0).contains(&final_step.state_after.heart.trust));
    }

    #[test]
    fn boundary_pressure_sequence_becomes_defensive() {
        let initial = sample_core_state();
        let events = [
            CoreEvent::boundary_pressure(0.55, 20),
            CoreEvent::boundary_pressure(0.80, 21),
            CoreEvent::boundary_pressure(0.95, 22),
        ];

        let steps = run_scenario_steps(&initial, &events);
        let final_step = steps.last().unwrap();

        assert!(steps.iter().any(|step| {
            step.evaluation.reasons.iter().any(|reason| {
                matches!(
                    reason,
                    neo_core_contracts::SoulEvaluationReason::BoundaryTouched
                )
            })
        }));
        assert!(steps.iter().any(|step| {
            step.evaluation.reasons.iter().any(|reason| {
                matches!(
                    reason,
                    neo_core_contracts::SoulEvaluationReason::BoundaryViolated
                )
            })
        }));
        assert!(final_step.state_after.heart.stress > initial.heart.stress);
        assert!(final_step.state_after.heart.comfort < initial.heart.comfort);
        assert!(final_step.state_after.heart.trust < initial.heart.trust);
        assert!(steps
            .iter()
            .any(|step| has_condition(&step.result, HeartCondition::Defensive)));
        assert!(steps.iter().any(|step| {
            has_impulse(&step.result, HeartImpulse::ProtectTrust)
                || has_impulse(&step.result, HeartImpulse::Stabilize)
        }));
    }

    #[test]
    fn recovery_sequence_trends_back_toward_baseline() {
        let initial = sample_core_state();
        let stress_events = [
            CoreEvent::boundary_pressure(0.95, 30),
            CoreEvent::negative_signal(0.85, 31),
        ];
        let stressed_state = run_scenario(&initial, &stress_events);
        let tick_events = [
            CoreEvent::tick(40),
            CoreEvent::tick(41),
            CoreEvent::tick(42),
            CoreEvent::tick(43),
            CoreEvent::tick(44),
        ];

        let recovery_steps = run_scenario_steps(&stressed_state, &tick_events);
        let final_step = recovery_steps.last().unwrap();
        let baseline = Heart::baseline();

        assert!(final_step.state_after.heart.stress < stressed_state.heart.stress);
        assert!(
            (final_step.state_after.heart.energy - baseline.energy).abs()
                < (stressed_state.heart.energy - baseline.energy).abs()
        );
        assert!(
            (final_step.state_after.heart.comfort - baseline.comfort).abs()
                < (stressed_state.heart.comfort - baseline.comfort).abs()
        );
        assert!(recovery_steps.windows(2).all(|pair| {
            pair[1].state_after.heart.stress <= pair[0].state_after.heart.stress + 0.0001
        }));
    }

    #[test]
    fn mixed_signal_sequence_is_deterministic_and_clamped() {
        let initial = sample_core_state();
        let events = [
            CoreEvent::positive_signal(0.70, 50),
            CoreEvent::uncertainty_signal(0.65, 51),
            CoreEvent::positive_signal(0.40, 52),
            CoreEvent::boundary_pressure(0.75, 53),
            CoreEvent::tick(54),
        ];

        let left = run_scenario_steps(&initial, &events);
        let right = run_scenario_steps(&initial, &events);
        let final_state = &left.last().unwrap().state_after.heart;

        assert_eq!(left, right);
        assert!((0.0..=1.0).contains(&final_state.energy));
        assert!((0.0..=1.0).contains(&final_state.curiosity));
        assert!((0.0..=1.0).contains(&final_state.trust));
        assert!((0.0..=1.0).contains(&final_state.stress));
        assert!((0.0..=1.0).contains(&final_state.comfort));
        assert!((0.0..=1.0).contains(&final_state.attachment));
        assert!(left
            .iter()
            .any(|step| !step.result.impulses.is_empty() || !step.result.conditions.is_empty()));
    }

    #[test]
    fn low_energy_sequence_weakens_engagement() {
        let mut initial = sample_core_state();
        initial.heart.energy = 0.18;
        let events = [CoreEvent::positive_signal(0.95, 60)];

        let steps = run_scenario_steps(&initial, &events);
        let step = steps.first().unwrap();

        assert!(step.state_after.heart.trust > initial.heart.trust);
        assert!(step.state_after.heart.comfort > initial.heart.comfort);
        assert!(!has_impulse(&step.result, HeartImpulse::Engage));
        assert!(
            has_impulse(&step.result, HeartImpulse::Stabilize)
                || has_impulse(&step.result, HeartImpulse::Observe)
        );
        assert!(has_condition(&step.result, HeartCondition::LowEnergy));
    }
}
