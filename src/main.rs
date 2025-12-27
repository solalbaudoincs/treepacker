use treepacker::init::{RandomInitializer, GreedyInitializer, TiledInitializer, SpiralInitializer, GridInitializer, Initializer};
use treepacker::eval::ScoreEvaluator;
use treepacker::solver::{SimulatedAnnealingSolver, Solver};
use treepacker::neighborhood::{MoveRandomTree, RandomNeighborhood,Physics, NeighborhoodRegistry,Slide, Rotate, SwapTrees, Gravitate};

use treepacker::prelude::Submission;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut solver = SimulatedAnnealingSolver{};
    let evaluator = ScoreEvaluator{};
    let neighborhood = RandomNeighborhood::new(vec![
        NeighborhoodRegistry::MoveRandomTree(MoveRandomTree),
        NeighborhoodRegistry::Slide(Slide),
        NeighborhoodRegistry::Gravitate(Gravitate{strength: 2.0}),
        NeighborhoodRegistry::Rotate(Rotate{max_angle_change: 1.0}),
        NeighborhoodRegistry::SwapTrees(SwapTrees),
        NeighborhoodRegistry::Physics(Physics::default()),
    ], vec![0.0,  1.0, 0.0, 0.0,0.0, 0.0]);

    let configurations = Solver::<ScoreEvaluator, RandomNeighborhood, TiledInitializer>::solve(&mut solver, evaluator, neighborhood);
    let mut total_score = 0.0;
    for (i, config) in configurations.iter().enumerate() {
        //println!("Configuration {}: {} trees", i, config.forest.len());
        let score = config.score();
        total_score += score;
}
    println!("Total Score: {}", total_score);
    let submission = Submission::new(configurations);
    submission.save_csv("submission.csv")
}
