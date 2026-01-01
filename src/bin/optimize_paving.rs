use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::eval::{AreaEvaluator};
use treepacker::heuristics::SimplexOptimizer;
use treepacker::solver::paving::PavingSolver;
use treepacker::objectives::{TwoTreeLineObjective, TwoTreeAreaObjective};
use treepacker::submission_io::submission::Submission;

fn main() {
    let precision = 5;
    let eval = AreaEvaluator {};
    // Use Simplex/Nelder-Mead optimization
    let optimizer = SimplexOptimizer::new(10000);
    
    let angle_range = (0.0, 360.0);
    let y_range = (-0.7, 0.7);

    // 1. Run optimization once for a reference tree count
    let nb_trees_ref = 100;
    println!("=== Running Simplex Optimization for {} trees ===", nb_trees_ref);
    
    let objective = TwoTreeAreaObjective::new(nb_trees_ref, precision, eval.clone());
    
    let (best_params, best_score) =
        optimizer.optimize(angle_range, y_range, move |x| objective.score(x));

    let best_angle = best_params[0];
    let best_dy = best_params[1];

    println!("Optimization finished!");
    println!("Best Angle: {:.2}, Best DY: {:.4}, Score: {:.6}", best_angle, best_dy, best_score);

    // 2. Create the optimal two-trees configuration with these parameters
    let tree1 = ChristmasTree::new(0.0, best_dy, best_angle);
    let two_trees_config = PavingSolver::<AreaEvaluator>::create_initial_two_trees_config(tree1, precision);
    
    println!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // 3. Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 {
            println!("Processing {} trees...", nb_trees);
        }
        
        let mut solver = PavingSolver::new(two_trees_config.clone(), nb_trees, eval.clone(), precision);
        solver.pave_rectangle();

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
