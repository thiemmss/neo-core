use neo_core_contracts::Heart;

pub fn clamp_unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

pub fn normalize_heart(heart: &mut Heart) {
    heart.energy = clamp_unit(heart.energy);
    heart.curiosity = clamp_unit(heart.curiosity);
    heart.trust = clamp_unit(heart.trust);
    heart.stress = clamp_unit(heart.stress);
    heart.comfort = clamp_unit(heart.comfort);
    heart.attachment = clamp_unit(heart.attachment);
}

pub fn recover_toward_baseline(heart: &mut Heart) {
    let baseline = Heart::baseline();

    heart.energy = drift_toward(heart.energy, baseline.energy, 0.03);
    heart.curiosity = drift_toward(heart.curiosity, baseline.curiosity, 0.015);
    heart.trust = drift_toward(heart.trust, baseline.trust, 0.008);
    heart.stress = drift_toward(heart.stress, baseline.stress, 0.04);
    heart.comfort = drift_toward(heart.comfort, baseline.comfort, 0.03);
    heart.attachment = drift_toward(heart.attachment, baseline.attachment, 0.01);
}

pub fn heart_delta_magnitude(previous: &Heart, next: &Heart) -> f32 {
    let total = (next.energy - previous.energy).abs()
        + (next.curiosity - previous.curiosity).abs()
        + (next.trust - previous.trust).abs()
        + (next.stress - previous.stress).abs()
        + (next.comfort - previous.comfort).abs()
        + (next.attachment - previous.attachment).abs();

    (total / 6.0).clamp(0.0, 1.0)
}

fn drift_toward(current: f32, target: f32, rate: f32) -> f32 {
    let delta = (target - current) * rate;
    clamp_unit(current + delta)
}
