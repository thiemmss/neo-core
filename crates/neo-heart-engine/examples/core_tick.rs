use neo_core_contracts::{CoreEvent, CoreState};
use neo_heart_engine::HeartProcessor;
use neo_soul_engine::SoulEvaluator;

fn main() {
    let state = CoreState::default();
    let event = CoreEvent::tick(2);

    let soul_feedback = SoulEvaluator::new().evaluate(&state.soul, &event);
    let result = HeartProcessor::new().process(&state.heart, &event, &soul_feedback);

    println!("Tick processed at {}", event.occurred_at);
    println!("Soul evaluation: {:?}", soul_feedback);
    println!("Before: {:?}", state.heart);
    println!("After:  {:?}", result.heart);
    println!("Conditions: {:?}", result.conditions);
    println!("Impulses: {:?}", result.impulses);
}
