use treepacker::eval::ScoreEvaluator;
use treepacker::init::TiledInitializer;
use treepacker::neighborhood::{
    BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, Rotate, Slide, SwapTrees,
};
use treepacker::solver::{SimulatedAnnealingSolver, Solver};

use treepacker::prelude::Submission;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut solver = SimulatedAnnealingSolver {
        max_iterations: 1000,
    };
    let evaluator = ScoreEvaluator {};
    let neighborhood = BanditNeighborhood::new(
        vec![
            (
                NeighborhoodRegistry::MoveRandomTree(MoveRandomTree::new(10, 10.0, 10.0)),
                1.0,
            ),
            (NeighborhoodRegistry::Slide(Slide::new(10, 10.0)), 1.0),
            (NeighborhoodRegistry::Rotate(Rotate::new(10.0, 10)), 1.0),
            (NeighborhoodRegistry::SwapTrees(SwapTrees::new(10)), 1.0),
        ],
        0.9,
    );

    let mut configurations = Solver::<ScoreEvaluator, BanditNeighborhood, TiledInitializer>::solve(
        &mut solver,
        evaluator,
        neighborhood,
    );
    let mut total_score = 0.0;
    for config in configurations.iter_mut() {
        //println!("Configuration {}: {} trees", i, config.forest.len());
        let score = config.score();
        total_score += score;
    }
    println!("Total Score: {}", total_score);
    let mut submission = Submission::new(configurations);
    submission.save_csv("submission.csv")?;
    Ok(())
}
