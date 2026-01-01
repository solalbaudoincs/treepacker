use treepacker::eval::{Evaluator, ScoreEvaluator};
use treepacker::init::TiledInitializer;
use treepacker::neighborhood::{
    AffineSqueeze, BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, RotateSingleTree,
    SlideRandomTree, SwapTrees,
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
            (
                NeighborhoodRegistry::SlideRandomTree(SlideRandomTree::new(10, 10.0, 10.0)),
                1.0,
            ),
            (
                NeighborhoodRegistry::RotateSingleTree(RotateSingleTree::new(10.0, 10)),
                1.0,
            ),
            (NeighborhoodRegistry::SwapTrees(SwapTrees::new(10)), 1.0),
            (
                NeighborhoodRegistry::Squeeze(AffineSqueeze::new(10, 10.0, 10)),
                1.0,
            ),
        ],
        0.9,
        evaluator,
    );

    let mut configurations = Solver::<
        ScoreEvaluator,
        BanditNeighborhood<ScoreEvaluator>,
        TiledInitializer,
    >::solve(&mut solver, evaluator, neighborhood);
    let mut total_score = 0.0;
    for config in configurations.iter_mut() {
        let score = evaluator.evaluate(config);
        total_score += score;
    }
    println!("Total Score: {}", total_score);
    let mut submission = Submission::new(configurations);
    submission.save_csv("submission.csv")?;
    Ok(())
}
