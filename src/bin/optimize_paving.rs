use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::eval::{AreaEvaluator};
use treepacker::optimizers::{SimplexOptimizer, BayesianOptimizer, Optimizer};
use treepacker::utils::Paving;
use treepacker::objectives::{TwoTreeRectangleObjective, TwoTreeLineObjective, Objective};
use treepacker::submission_io::submission::Submission;

fn main() {
    let precision = 5;
    let pattern_dimensions_precision = 10;
    let max_iter = 1000;
    let alpha = 1.0;
    let gamma = 2.0;
    let sigma = 0.5;
    let rho = 0.5;
    let sd_tol = f64::EPSILON;
    let eval = AreaEvaluator {};
    // Use Simulated Annealing optimization
    let optimizer = BayesianOptimizer::new(max_iter, 42);
    
    let tree_angle_range = (0.0, 360.0);
    let dy_range = (-0.5, 0.5);

    // 1. Run optimization once for a reference tree count
    let nb_trees_ref = 100;
    let rectangle_dimensions = (3, 3);
    let line_dimensions = 25;
    println!("=== Running Simplex Optimization for {} trees ===", nb_trees_ref);
    
    let objective = TwoTreeRectangleObjective::new(
        rectangle_dimensions, precision, pattern_dimensions_precision, eval.clone()
    );
    
    let (best_params, best_score) =
        optimizer.optimize(
            tree_angle_range, dy_range, move |tree_angle, dy| objective.evaluate(tree_angle, dy)
        );

    let best_angle = best_params.0;
    let best_dy = best_params.1;

    println!("Optimization finished!");
    println!("Best Angle: {:.5}, Best DY: {:.5}, Score: {:.3}", best_angle, best_dy, best_score);

    // 2. Create the optimal two-trees configuration with these parameters
    let tree1 = ChristmasTree::new(0.0, 0.0, best_angle);
    let two_trees_config = Paving
        ::create_initial_two_trees_config(tree1, best_dy, precision);
    
    println!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // 3. Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 {
            println!("Processing {} trees...", nb_trees);
        }
        
        let mut solver = Paving::new(two_trees_config.clone(), nb_trees, precision, Some(pattern_dimensions_precision));
        solver.pave_optimal_square();

        all_configs.push(solver.pool.config_buffer.clone());
    }

    // 4. Save all configurations to submission
    println!("\n=== Saving submission ===");
    let mut submission = Submission::new(all_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        println!("Saved result to submission.csv");
    }
}
