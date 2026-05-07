use neo_core_contracts::{CoreEventKind, Heart, SoulEvaluationResult};

use crate::recovery::clamp_unit;

pub fn apply_pressure(heart: &mut Heart, event: &CoreEventKind, evaluation: &SoulEvaluationResult) {
    match event {
        CoreEventKind::NegativeSignal { severity } => {
            let severity = clamp_unit(*severity);
            heart.stress = clamp_unit(heart.stress + (0.12 * severity));
            heart.comfort = clamp_unit(heart.comfort - (0.10 * severity));
            heart.trust = clamp_unit(heart.trust - (0.04 * severity));
            heart.energy = clamp_unit(heart.energy - (0.05 * severity));
            heart.curiosity =
                clamp_unit(heart.curiosity - (evaluation.feedback.reflection_bias * 0.02));
        }
        CoreEventKind::UncertaintySignal { ambiguity } => {
            let ambiguity = clamp_unit(*ambiguity);
            heart.stress = clamp_unit(heart.stress + (0.10 * ambiguity));
            heart.comfort = clamp_unit(heart.comfort - (0.07 * ambiguity));
            heart.curiosity =
                clamp_unit(heart.curiosity + (0.05 * ambiguity) + (evaluation.intensity * 0.01));
            heart.energy = clamp_unit(heart.energy - (0.02 * ambiguity));
        }
        CoreEventKind::BoundaryPressure { severity } => {
            let severity = clamp_unit(*severity);
            let trust_loss = if evaluation.feedback.boundary_violated {
                0.05
            } else if evaluation.feedback.boundary_touched {
                0.04
            } else {
                0.06
            };
            let stress_gain = if evaluation.feedback.boundary_violated {
                0.13
            } else {
                0.11
            };
            let comfort_loss = if evaluation.feedback.boundary_violated {
                0.10
            } else {
                0.08
            };

            heart.stress = clamp_unit(heart.stress + (stress_gain * severity));
            heart.comfort = clamp_unit(heart.comfort - (comfort_loss * severity));
            heart.trust = clamp_unit(heart.trust - (trust_loss * severity));
            heart.attachment = clamp_unit(heart.attachment - (0.03 * severity));
        }
        _ => {}
    }
}
