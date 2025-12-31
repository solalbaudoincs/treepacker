mod profiling;

use treepacker::eval::ScoreEvaluator;
use treepacker::init::{GreedyInitializer, RandomInitializer, TiledInitializer};
use treepacker::neighborhood::{
    AffineSqueeze, BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, Rotate, Slide, SwapTrees
};
use treepacker::solver::{SimulatedAnnealingSolver, Solver};

use treepacker::prelude::Submission;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut solver = SimulatedAnnealingSolver {
        max_iterations: 1,
    };
    let evaluator = ScoreEvaluator {};
    let neighborhood = BanditNeighborhood::new(
        vec![
            // (
            //     NeighborhoodRegistry::MoveRandomTree(MoveRandomTree::new(10, 10.0, 10.0)),
            //     1.0,
            // ),
            (NeighborhoodRegistry::Slide(Slide::new(10, 10.0)), 1.0),
            (NeighborhoodRegistry::Rotate(Rotate::new(10.0, 10)), 1.0),
          //  (NeighborhoodRegistry::SwapTrees(SwapTrees::new(10)), 1.0),
           (NeighborhoodRegistry::Squeeze(AffineSqueeze{step: 0.05}), 0.9),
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
