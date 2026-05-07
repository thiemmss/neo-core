pub mod coherence;
pub mod evaluator;
pub mod feedback;

pub use coherence::{validate_soul, SoulValidationError};
pub use evaluator::SoulEvaluator;
pub use feedback::evaluate;
