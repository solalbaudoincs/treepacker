use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::eval::AreaEvaluator;
use treepacker::optimizers::{BayesianOptimizer, Optimizer};
use treepacker::utils::{PRECISION, Paving};
use treepacker::objectives::TwoTreeLayoutObjective;
use treepacker::submission_io::submission::Submission;
use treepacker::log_info;

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    let max_iter = 1000;
    
    let tree_angle_range = (0.0, 360.0);
    let dy_range = (-0.5, 0.5);

    // 1. Run optimization once for a reference tree count
    let nb_trees_ref = 100;
    let rectangle_dimensions = (3, 3);
    // let line_dimensions = 25;
    log_info!("=== Running Bayesian Optimization for {} trees ===", nb_trees_ref);
    
    let objective = TwoTreeLayoutObjective::new(
        (rectangle_dimensions.0, rectangle_dimensions.1), PRECISION
    );
    
    // Use Bayesian optimization
    let optimizer = BayesianOptimizer::new(max_iter, 42, objective);
    
    let ranges = vec![tree_angle_range, dy_range];
    let (best_params, best_score) = optimizer.optimize::<AreaEvaluator>(&ranges);

    let best_angle = best_params[0];
    let best_dy = best_params[1];

    log_info!("Optimization finished!");
    log_info!("Best Angle: {:.5}, Best DY: {:.5}, Score: {:.3}", best_angle, best_dy, best_score);

    // 2. Create the optimal two-trees configuration with these parameters
    let tree1 = ChristmasTree::new(0.0, 0.0, best_angle);
    let two_trees_config = Paving::create_initial_pattern_config(tree1, best_dy, PRECISION);
    
    log_info!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // 3. Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 {
            log_info!("Processing {} trees...", nb_trees);
        }
        
        let mut solver = Paving::new(nb_trees, PRECISION);
        solver.pave_optimal_square(&two_trees_config);

        all_configs.push(solver.pool.config_buffer.clone());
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
