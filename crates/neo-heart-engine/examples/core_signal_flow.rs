use neo_core_contracts::{CoreEvent, CoreState, Heart, HeartImpulse, Soul};
use neo_heart_engine::HeartProcessor;
use neo_soul_engine::SoulEvaluator;

fn main() {
    let soul_evaluator = SoulEvaluator::new();
    let heart_processor = HeartProcessor::new();
    let initial = sample_core_state();

    let positive = CoreEvent::positive_signal(0.9, 3);
    let positive_feedback = soul_evaluator.evaluate(&initial.soul, &positive);
    let after_positive = heart_processor.process(&initial.heart, &positive, &positive_feedback);

    let boundary = CoreEvent::boundary_pressure(0.85, 6);
    let boundary_feedback = soul_evaluator.evaluate(&initial.soul, &boundary);
    let after_boundary =
        heart_processor.process(&after_positive.heart, &boundary, &boundary_feedback);

    println!("Event: {:?}", positive.kind);
    println!("SoulEvaluationResult: {:?}", positive_feedback);
    println!("Heart before: {:?}", initial.heart);
    println!("Heart after:  {:?}", after_positive.heart);
    println!("HeartCondition: {:?}", after_positive.conditions);
    println!(
        "Heart intensity/confidence: {:.2} / {:.2}",
        after_positive.intensity, after_positive.confidence
    );
    println!("HeartImpulses: {:?}", after_positive.impulses);
    println!(
        "Engage emitted: {}",
        after_positive.impulses.contains(&HeartImpulse::Engage)
    );
    println!();
    println!("Event: {:?}", boundary.kind);
    println!("SoulEvaluationResult: {:?}", boundary_feedback);
    println!("Heart before: {:?}", after_positive.heart);
    println!("Heart after:  {:?}", after_boundary.heart);
    println!("HeartCondition: {:?}", after_boundary.conditions);
    println!(
        "Heart intensity/confidence: {:.2} / {:.2}",
        after_boundary.intensity, after_boundary.confidence
    );
    println!("HeartImpulses: {:?}", after_boundary.impulses);
    println!(
        "ProtectTrust emitted: {}",
        after_boundary
            .impulses
            .contains(&HeartImpulse::ProtectTrust)
    );
}

fn sample_core_state() -> CoreState {
    CoreState::new(
        Soul::new(
            "neo-alpha",
            vec!["be trustworthy".to_string(), "remain curious".to_string()],
            vec!["protect user intent".to_string()],
            "grow through grounded interaction",
        ),
        Heart::new(0.80, 0.72, 0.65, 0.18, 0.74, 0.45),
        1,
        1,
        1,
    )
}
