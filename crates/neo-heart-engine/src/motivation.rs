use neo_core_contracts::{
    CoreEventKind, Heart, HeartCondition, HeartImpulse, SoulEvaluationResult,
};

use crate::recovery::clamp_unit;

pub fn apply_motivation(
    heart: &mut Heart,
    event: &CoreEventKind,
    evaluation: &SoulEvaluationResult,
) {
    match event {
        CoreEventKind::UserInteraction { warmth, intensity } => {
            let warmth = clamp_unit(*warmth);
            let intensity = clamp_unit(*intensity);
            let engagement_scale = if evaluation.feedback.aligned {
                1.0
            } else {
                0.75
            };

            heart.energy = clamp_unit(heart.energy - (0.01 * intensity));
            heart.trust = clamp_unit(heart.trust + (0.06 * warmth * intensity * engagement_scale));
            heart.comfort =
                clamp_unit(heart.comfort + (0.05 * warmth * intensity * engagement_scale));
            heart.stress = clamp_unit(heart.stress - (0.04 * warmth * intensity));
            heart.curiosity =
                clamp_unit(heart.curiosity + (0.02 * intensity) + (evaluation.intensity * 0.01));
            heart.attachment = clamp_unit(heart.attachment + (0.03 * warmth));
        }
        CoreEventKind::PositiveSignal { strength } => {
            let strength = clamp_unit(*strength);
            let engagement_bonus = if evaluation.feedback.aligned {
                0.02
            } else {
                0.0
            };
            let trust_bonus = if evaluation.feedback.trust_relevant {
                0.015
            } else {
                0.0
            };
            let purpose_bonus = if evaluation.feedback.purpose_relevant {
                0.01
            } else {
                0.0
            };
            let intensity_bonus = evaluation.intensity * 0.02;

            heart.trust = clamp_unit(
                heart.trust + (0.08 * strength) + engagement_bonus + trust_bonus + intensity_bonus,
            );
            heart.comfort =
                clamp_unit(heart.comfort + (0.07 * strength) + engagement_bonus + intensity_bonus);
            heart.curiosity = clamp_unit(
                heart.curiosity + (0.04 * strength) + purpose_bonus + (evaluation.intensity * 0.01),
            );
            heart.stress = clamp_unit(heart.stress - (0.05 * strength));
            heart.energy = clamp_unit(heart.energy + (0.03 * strength));
        }
        CoreEventKind::MemoryLinked { resonance } => {
            let resonance = clamp_unit(*resonance);

            heart.trust = clamp_unit(heart.trust + (0.07 * resonance));
            heart.comfort = clamp_unit(heart.comfort + (0.05 * resonance));
            heart.attachment = clamp_unit(heart.attachment + (0.06 * resonance));
            heart.curiosity = clamp_unit(heart.curiosity + (0.02 * resonance));
        }
        _ => {}
    }
}

pub fn derive_impulses(
    previous: &Heart,
    next: &Heart,
    event: &CoreEventKind,
    evaluation: &SoulEvaluationResult,
) -> Vec<HeartImpulse> {
    let mut impulses = Vec::new();
    let low_energy = next.energy <= 0.30;

    match event {
        CoreEventKind::Tick => push_unique(&mut impulses, HeartImpulse::Observe),
        CoreEventKind::UserInteraction { warmth, intensity } => {
            if (*warmth * *intensity) >= 0.35 && evaluation.feedback.aligned && !low_energy {
                push_unique(&mut impulses, HeartImpulse::Engage);
            } else {
                push_unique(&mut impulses, HeartImpulse::Observe);
            }
        }
        CoreEventKind::PositiveSignal { .. } | CoreEventKind::MemoryLinked { .. } => {
            if evaluation.feedback.aligned && !low_energy {
                push_unique(&mut impulses, HeartImpulse::Engage);
            }
            push_unique(&mut impulses, HeartImpulse::Observe);
        }
        CoreEventKind::NegativeSignal { .. } => {
            push_unique(&mut impulses, HeartImpulse::Reflect);
            push_unique(&mut impulses, HeartImpulse::Stabilize);
        }
        CoreEventKind::UncertaintySignal { .. } => {
            push_unique(&mut impulses, HeartImpulse::SeekClarity);
            push_unique(&mut impulses, HeartImpulse::Observe);
        }
        CoreEventKind::BoundaryPressure { .. } => {
            if evaluation.feedback.boundary_touched || evaluation.feedback.boundary_violated {
                push_unique(&mut impulses, HeartImpulse::ProtectTrust);
            }
            push_unique(&mut impulses, HeartImpulse::Stabilize);
        }
    }

    if next.stress >= 0.78 || next.comfort <= 0.22 {
        push_unique(&mut impulses, HeartImpulse::Withdraw);
    }

    if next.stress >= 0.60 {
        push_unique(&mut impulses, HeartImpulse::Stabilize);
    }

    if next.curiosity >= 0.75
        && next.trust >= 0.55
        && next.stress < 0.50
        && next.comfort >= previous.comfort
    {
        push_unique(&mut impulses, HeartImpulse::Observe);
    }

    if next.trust < previous.trust
        && (evaluation.feedback.boundary_touched || evaluation.feedback.boundary_violated)
    {
        push_unique(&mut impulses, HeartImpulse::ProtectTrust);
    }

    if evaluation.feedback.requests_clarity {
        push_unique(&mut impulses, HeartImpulse::SeekClarity);
    }

    if low_energy && impulses.contains(&HeartImpulse::Engage) {
        impulses.retain(|impulse| impulse != &HeartImpulse::Engage);
        push_unique(&mut impulses, HeartImpulse::Stabilize);
    }

    impulses
}

pub fn derive_conditions(
    heart: &Heart,
    impulses: &[HeartImpulse],
    evaluation: &SoulEvaluationResult,
) -> Vec<HeartCondition> {
    let mut conditions = Vec::new();

    if heart.trust >= 0.65 && heart.comfort >= 0.68 && heart.stress < 0.35 {
        push_condition(&mut conditions, HeartCondition::Open);
    }
    if heart.stress >= 0.55
        || evaluation.feedback.boundary_violated
        || evaluation.feedback.misaligned
    {
        push_condition(&mut conditions, HeartCondition::Defensive);
    }
    if heart.curiosity >= 0.70 {
        push_condition(&mut conditions, HeartCondition::Curious);
    }
    if heart.attachment >= 0.55 {
        push_condition(&mut conditions, HeartCondition::Attached);
    }
    if heart.energy <= 0.30 {
        push_condition(&mut conditions, HeartCondition::LowEnergy);
    }
    if heart.stress >= 0.80 {
        push_condition(&mut conditions, HeartCondition::Overloaded);
    }
    if impulses.contains(&HeartImpulse::Withdraw) {
        push_condition(&mut conditions, HeartCondition::Withdrawn);
    }
    if impulses.contains(&HeartImpulse::Stabilize) {
        push_condition(&mut conditions, HeartCondition::Stabilizing);
    }

    if conditions.is_empty() {
        push_condition(&mut conditions, HeartCondition::Open);
    }

    conditions
}

fn push_unique(impulses: &mut Vec<HeartImpulse>, impulse: HeartImpulse) {
    if !impulses.contains(&impulse) {
        impulses.push(impulse);
    }
}

fn push_condition(conditions: &mut Vec<HeartCondition>, condition: HeartCondition) {
    if !conditions.contains(&condition) {
        conditions.push(condition);
    }
}
