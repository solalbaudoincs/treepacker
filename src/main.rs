use treepacker::eval::{Evaluator, ScoreEvaluator};
use treepacker::heuristic::init::TiledInitializer;
use treepacker::heuristic::neighborhood::{
    AffineSqueeze, BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, RotateSingleTree,
    SlideRandomTree, SwapTrees,
};
use treepacker::heuristic::solver::{SimulatedAnnealingSolver, Solver};

use treepacker::prelude::Submission;
use treepacker::log_info;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    treepacker::utils::signal::install_ctrlc_handler();

    let mut solver = SimulatedAnnealingSolver {
        max_iterations: 1000,
    };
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
    );

    let mut configurations = Solver::<
        BanditNeighborhood,
        TiledInitializer,
    >::solve::<ScoreEvaluator>(&mut solver, neighborhood);
    let mut total_score = 0.0;
    for config in configurations.iter_mut() {
        let score = ScoreEvaluator::evaluate(config);
        total_score += score;
    }
    log_info!("Total Score: {}", total_score);
    let mut submission = Submission::new(configurations);
    submission.save_csv("submission.csv")?;
    Ok(())
}
