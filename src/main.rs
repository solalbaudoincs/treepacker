use treepacker::eval::ScoreEvaluator;
use treepacker::init::TiledInitializer;
use treepacker::neighborhood::{
    BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, Rotate, Slide, SwapTrees,
};
use treepacker::solver::{SimulatedAnnealingSolver, Solver};

use treepacker::prelude::Submission;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut solver = SimulatedAnnealingSolver {
        max_iterations: 100,
    };
    let evaluator = ScoreEvaluator {};
    let neighborhood = BanditNeighborhood::new(
        vec![
            (NeighborhoodRegistry::MoveRandomTree(MoveRandomTree), 1.0),
            (NeighborhoodRegistry::Slide(Slide), 1.0),
            (
                NeighborhoodRegistry::Rotate(Rotate {
                    max_angle_change: 10.0,
                }),
                1.0,
            ),
            (NeighborhoodRegistry::SwapTrees(SwapTrees), 1.0),
        ],
        0.9,
    );

    let configurations = Solver::<ScoreEvaluator, BanditNeighborhood, TiledInitializer>::solve(
        &mut solver,
        evaluator,
        neighborhood,
    );
    let mut total_score = 0.0;
    for config in configurations.iter() {
        //println!("Configuration {}: {} trees", i, config.forest.len());
        let score = config.score();
        total_score += score;
    }
    println!("Total Score: {}", total_score);
    let submission = Submission::new(configurations);
    submission.save_csv("submission.csv")
}
