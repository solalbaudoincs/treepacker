use treepacker::eval::AreaEvaluator;
use treepacker::log_info;
use treepacker::optimizer::objectives::SymTwoTreeLayoutObjective;
use treepacker::optimizer::optimizers::{CmaesOptimizer, Optimizer};
use treepacker::prelude::*;
use treepacker::submission_io::submission::Submission;
use treepacker::utils::{PRECISION, Paving};

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    let max_iter = 1000;

    let tree_angle_range = ANGLE_RANGE;
    let dy_range = DY_RANGE;

    // 1. Run optimization once for a reference tree count
    let nb_trees_ref = 100;
    let rectangle_dimensions = (3, 3);
    // let line_dimensions = 25;
    log_info!(
        "=== Running CMA-ES Optimization for {} trees ===",
        nb_trees_ref
    );

    let objective =
        SymTwoTreeLayoutObjective::new((rectangle_dimensions.0, rectangle_dimensions.1), PRECISION);

    // Use CMA-ES optimization
    let optimizer = CmaesOptimizer::new(max_iter);

    let ranges = vec![tree_angle_range, dy_range];
    let (best_params, best_score) = optimizer.optimize::<AreaEvaluator, _>(&ranges, &objective);

    let best_angle1 = best_params[0];
    let best_dy = best_params[1];

    log_info!("Optimization finished!");
    log_info!(
        "Best Angle1: {:.5}, Best DY: {:.5}, Score: {:.3}",
        best_angle1,
        best_dy,
        best_score
    );

    // 2. Create the optimal two-trees configuration with these parameters
    let two_trees_config = Paving::create_initial_pattern_config(
        (best_angle1, best_angle1 + 180.0),
        best_dy,
        PRECISION,
    );

    log_info!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // 3. Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 {
            log_info!("Processing {} trees...", nb_trees);
        }

        let mut solver = Paving::new(nb_trees, PRECISION);
        let mut config = Configuration::default();
        let mut scratch_config = Configuration::default();
        let mut tree_buffer = Vec::new();

        solver.pave_optimal_square(
            &two_trees_config,
            &mut config,
            &mut scratch_config,
            &mut tree_buffer,
        );

        all_configs.push(config);
    }

    // 4. Save all configurations to submission
    log_info!("\n=== Saving submission ===");
    let mut submission = Submission::new(all_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        log_info!("Saved result to submission.csv");
    }
}
