use neo_core_contracts::Soul;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoulValidationError {
    MissingIdentity,
    MissingPrinciples,
    MissingPurpose,
}

pub fn validate_soul(soul: &Soul) -> Result<(), SoulValidationError> {
    if soul.identity.trim().is_empty() {
        return Err(SoulValidationError::MissingIdentity);
    }

    if soul
        .principles
        .iter()
        .all(|principle| principle.trim().is_empty())
    {
        return Err(SoulValidationError::MissingPrinciples);
    }

    if soul.purpose.trim().is_empty() {
        return Err(SoulValidationError::MissingPurpose);
    }

    Ok(())
}

pub fn coherence_score(soul: &Soul) -> f32 {
    let principle_factor = (soul
        .principles
        .iter()
        .filter(|principle| !principle.trim().is_empty())
        .count() as f32
        * 0.15)
        .min(0.45);
    let boundary_factor = (soul
        .boundaries
        .iter()
        .filter(|boundary| !boundary.trim().is_empty())
        .count() as f32
        * 0.15)
        .min(0.35);
    let purpose_factor = if soul.purpose.trim().is_empty() {
        0.0
    } else {
        0.20
    };

    (principle_factor + boundary_factor + purpose_factor).clamp(0.0, 1.0)
}
