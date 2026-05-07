#[derive(Debug, Clone, PartialEq)]
pub struct SoulFeedback {
    pub aligned: bool,
    pub misaligned: bool,
    pub boundary_touched: bool,
    pub boundary_violated: bool,
    pub purpose_relevant: bool,
    pub trust_relevant: bool,
    pub neutral: bool,
    pub requests_clarity: bool,
    pub reflection_bias: f32,
}

impl SoulFeedback {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        aligned: bool,
        misaligned: bool,
        boundary_touched: bool,
        boundary_violated: bool,
        purpose_relevant: bool,
        trust_relevant: bool,
        neutral: bool,
        requests_clarity: bool,
        reflection_bias: f32,
    ) -> Self {
        Self {
            aligned,
            misaligned,
            boundary_touched,
            boundary_violated,
            purpose_relevant,
            trust_relevant,
            neutral,
            requests_clarity,
            reflection_bias,
        }
    }

    pub fn neutral() -> Self {
        Self::new(false, false, false, false, false, false, true, false, 0.0)
    }
}

impl Default for SoulFeedback {
    fn default() -> Self {
        Self::neutral()
    }
}
