#[derive(Debug, Clone, PartialEq)]
pub enum CoreEventKind {
    Tick,
    UserInteraction { warmth: f32, intensity: f32 },
    PositiveSignal { strength: f32 },
    NegativeSignal { severity: f32 },
    UncertaintySignal { ambiguity: f32 },
    MemoryLinked { resonance: f32 },
    BoundaryPressure { severity: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoreEvent {
    pub kind: CoreEventKind,
    pub occurred_at: u64,
}

impl CoreEvent {
    pub fn new(kind: CoreEventKind, occurred_at: u64) -> Self {
        Self { kind, occurred_at }
    }

    pub fn tick(occurred_at: u64) -> Self {
        Self::new(CoreEventKind::Tick, occurred_at)
    }

    pub fn user_interaction(warmth: f32, intensity: f32, occurred_at: u64) -> Self {
        Self::new(
            CoreEventKind::UserInteraction { warmth, intensity },
            occurred_at,
        )
    }

    pub fn positive_signal(strength: f32, occurred_at: u64) -> Self {
        Self::new(CoreEventKind::PositiveSignal { strength }, occurred_at)
    }

    pub fn negative_signal(severity: f32, occurred_at: u64) -> Self {
        Self::new(CoreEventKind::NegativeSignal { severity }, occurred_at)
    }

    pub fn uncertainty_signal(ambiguity: f32, occurred_at: u64) -> Self {
        Self::new(CoreEventKind::UncertaintySignal { ambiguity }, occurred_at)
    }

    pub fn memory_linked(resonance: f32, occurred_at: u64) -> Self {
        Self::new(CoreEventKind::MemoryLinked { resonance }, occurred_at)
    }

    pub fn boundary_pressure(severity: f32, occurred_at: u64) -> Self {
        Self::new(CoreEventKind::BoundaryPressure { severity }, occurred_at)
    }
}
