#[derive(Debug, Clone, PartialEq)]
pub struct Heart {
    pub energy: f32,
    pub curiosity: f32,
    pub trust: f32,
    pub stress: f32,
    pub comfort: f32,
    pub attachment: f32,
}

impl Heart {
    pub fn new(
        energy: f32,
        curiosity: f32,
        trust: f32,
        stress: f32,
        comfort: f32,
        attachment: f32,
    ) -> Self {
        Self {
            energy,
            curiosity,
            trust,
            stress,
            comfort,
            attachment,
        }
    }

    pub fn baseline() -> Self {
        Self::default()
    }
}

impl Default for Heart {
    fn default() -> Self {
        Self::new(0.75, 0.60, 0.55, 0.20, 0.70, 0.40)
    }
}
