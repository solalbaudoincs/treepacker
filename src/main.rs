use treepacker::init::RandomInitializer;
use treepacker::eval::ScoreEvaluator;
use treepacker::solver::{SimulatedAnnealingSolver, Solver};
use treepacker::neighborhood::MoveRandomTree;

use treepacker::prelude::Submission;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut solver = SimulatedAnnealingSolver{};
    let evaluator = ScoreEvaluator{};
    let neighborhood = MoveRandomTree{};

    let configurations = Solver::<ScoreEvaluator, MoveRandomTree, RandomInitializer>::solve(&mut solver, evaluator, neighborhood);
    let mut total_score = 0.0;
    for (i, config) in configurations.iter().enumerate() {
        println!("Configuration {}: {} trees", i, config.forest.len());
        let score = config.score();
        println!("Score: {}", score);
        total_score += score;
}
    println!("Total Score: {}", total_score);
    let submission = Submission::new(configurations);
    submission.save_csv("submission.json")
}
