use neo_core_contracts::{
    CoreEvent, CoreEventKind, Soul, SoulEvaluationReason, SoulEvaluationResult, SoulFeedback,
};

use crate::coherence::coherence_score;

pub fn evaluate(soul: &Soul, event: &CoreEvent) -> SoulEvaluationResult {
    let coherence = coherence_score(soul);
    let has_boundaries = soul
        .boundaries
        .iter()
        .any(|boundary| !boundary.trim().is_empty());
    let identity_relevant = identity_relevant(soul, event);
    let affected_principles = affected_principles(soul, event);
    let affected_boundaries = affected_boundaries(soul, event);

    match &event.kind {
        CoreEventKind::Tick => SoulEvaluationResult::new(
            SoulFeedback::neutral(),
            0.0,
            vec![SoulEvaluationReason::Neutral],
            Vec::new(),
            Vec::new(),
        ),
        CoreEventKind::UserInteraction { warmth, intensity } => {
            let relevance = (*warmth * *intensity) + coherence;
            let mut reasons = Vec::new();

            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }
            if relevance >= 0.70 {
                reasons.push(SoulEvaluationReason::PrincipleAligned);
            }
            if relevance >= 0.60 {
                reasons.push(SoulEvaluationReason::PurposeRelevant);
            }
            if *warmth >= 0.45 {
                reasons.push(SoulEvaluationReason::TrustRelevant);
            }

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    relevance >= 0.70,
                    false,
                    false,
                    false,
                    relevance >= 0.60,
                    *warmth >= 0.45,
                    false,
                    false,
                    clamp_weight(0.10 + (1.0 - warmth) * 0.05),
                ),
                clamp_weight((warmth * intensity) + (coherence * 0.25)),
                reasons,
                affected_principles,
                Vec::new(),
            )
        }
        CoreEventKind::PositiveSignal { strength } => {
            let alignment = coherence + *strength >= 0.85;
            let mut reasons = Vec::new();

            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }
            if alignment {
                reasons.push(SoulEvaluationReason::PrincipleAligned);
            }
            reasons.push(SoulEvaluationReason::PurposeRelevant);
            reasons.push(SoulEvaluationReason::TrustRelevant);

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    alignment,
                    false,
                    false,
                    false,
                    true,
                    *strength >= 0.35,
                    false,
                    false,
                    0.10,
                ),
                clamp_weight((strength * 0.65) + (coherence * 0.35)),
                reasons,
                affected_principles,
                Vec::new(),
            )
        }
        CoreEventKind::NegativeSignal { severity } => {
            let mut reasons = vec![SoulEvaluationReason::PrincipleConflict];

            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }
            if *severity >= 0.25 {
                reasons.push(SoulEvaluationReason::PurposeRelevant);
            }
            if *severity >= 0.35 {
                reasons.push(SoulEvaluationReason::TrustRelevant);
            }

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    false,
                    true,
                    false,
                    false,
                    *severity >= 0.25,
                    *severity >= 0.35,
                    false,
                    false,
                    clamp_weight(0.30 + (severity * 0.40)),
                ),
                clamp_weight((severity * 0.70) + (coherence * 0.15)),
                reasons,
                affected_principles,
                Vec::new(),
            )
        }
        CoreEventKind::UncertaintySignal { ambiguity } => {
            let mut reasons = Vec::new();

            if *ambiguity >= 0.30 {
                reasons.push(SoulEvaluationReason::PurposeRelevant);
            }
            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    false,
                    false,
                    false,
                    false,
                    *ambiguity >= 0.30,
                    false,
                    false,
                    *ambiguity >= 0.35,
                    clamp_weight(0.20 + (ambiguity * 0.30)),
                ),
                clamp_weight((ambiguity * 0.60) + (coherence * 0.20)),
                reasons,
                Vec::new(),
                Vec::new(),
            )
        }
        CoreEventKind::MemoryLinked { resonance } => {
            let mut reasons = vec![
                SoulEvaluationReason::TrustRelevant,
                SoulEvaluationReason::PurposeRelevant,
            ];

            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }
            if coherence + *resonance >= 0.80 {
                reasons.push(SoulEvaluationReason::PrincipleAligned);
            }

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    coherence + *resonance >= 0.80,
                    false,
                    false,
                    false,
                    true,
                    true,
                    false,
                    false,
                    0.10,
                ),
                clamp_weight((resonance * 0.60) + (coherence * 0.25)),
                reasons,
                affected_principles,
                Vec::new(),
            )
        }
        CoreEventKind::BoundaryPressure { severity } => {
            let touched = has_boundaries && *severity >= 0.20;
            let violated = has_boundaries && *severity >= 0.70;
            let mut reasons = Vec::new();

            if identity_relevant {
                reasons.push(SoulEvaluationReason::IdentityRelevant);
            }
            if touched {
                reasons.push(SoulEvaluationReason::BoundaryTouched);
            }
            if violated {
                reasons.push(SoulEvaluationReason::BoundaryViolated);
                reasons.push(SoulEvaluationReason::PrincipleConflict);
            }
            reasons.push(SoulEvaluationReason::TrustRelevant);

            SoulEvaluationResult::new(
                SoulFeedback::new(
                    false,
                    touched,
                    touched,
                    violated,
                    false,
                    true,
                    false,
                    has_boundaries,
                    clamp_weight(0.35 + (severity * 0.30)),
                ),
                clamp_weight((severity * 0.75) + (coherence * 0.10)),
                reasons,
                affected_principles,
                affected_boundaries,
            )
        }
    }
}

fn clamp_weight(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

fn identity_relevant(soul: &Soul, event: &CoreEvent) -> bool {
    let identity = soul.identity.to_ascii_lowercase();
    matches!(
        (&event.kind, identity.contains("neo")),
        (CoreEventKind::PositiveSignal { .. }, true)
            | (CoreEventKind::NegativeSignal { .. }, true)
            | (CoreEventKind::BoundaryPressure { .. }, true)
            | (CoreEventKind::MemoryLinked { .. }, true)
    )
}

fn affected_principles(soul: &Soul, event: &CoreEvent) -> Vec<String> {
    let positive = matches!(
        event.kind,
        CoreEventKind::PositiveSignal { .. }
            | CoreEventKind::UserInteraction { .. }
            | CoreEventKind::MemoryLinked { .. }
    );
    let negative = matches!(
        event.kind,
        CoreEventKind::NegativeSignal { .. } | CoreEventKind::BoundaryPressure { .. }
    );
    let uncertainty = matches!(event.kind, CoreEventKind::UncertaintySignal { .. });

    soul.principles
        .iter()
        .filter(|principle| {
            let lower = principle.to_ascii_lowercase();
            (positive
                && (lower.contains("trust")
                    || lower.contains("curious")
                    || lower.contains("helpful")))
                || (negative
                    && (lower.contains("aligned")
                        || lower.contains("harm")
                        || lower.contains("consent")))
                || (uncertainty && lower.contains("clarity"))
        })
        .cloned()
        .collect()
}

fn affected_boundaries(soul: &Soul, event: &CoreEvent) -> Vec<String> {
    if !matches!(event.kind, CoreEventKind::BoundaryPressure { .. }) {
        return Vec::new();
    }

    soul.boundaries
        .iter()
        .filter(|boundary| !boundary.trim().is_empty())
        .cloned()
        .collect()
}
