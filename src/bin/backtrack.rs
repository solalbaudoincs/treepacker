use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::eval::{ScoreEvaluator};
use treepacker::utils::{Paving, PRECISION};
use treepacker::solver::BacktrackingSolver;
use treepacker::visualisation::plot_config;

fn main() {
    println!("=== Backtracking Solver ===\n");

    // Parameters
    let nb_trees = 180;
    let max_steps = 1;
    let optimizer_max_iter = 500;
    let seed = 42;
    
    // Create initial pattern configuration
    println!("Creating initial pattern...");
    let tree = ChristmasTree::new(0.0, 0.0, 291.50);
    let dy = 0.0629;

    let pattern_config = Paving::create_initial_pattern_config(tree, dy, PRECISION);
    
    println!("Initial pattern has {} trees", pattern_config.forest.len());
    
    // Create solver
    let mut solver = BacktrackingSolver::new(max_steps, 1.0, optimizer_max_iter, seed);
    solver.pre_allocate(nb_trees);

    // Evaluate initial configuration
    solver.initialize(&pattern_config, nb_trees, PRECISION);
    let initial_score = solver.get_best_score::<ScoreEvaluator>();
    
    // Run backtracking
    println!("\nRunning backtracking for {} steps...", max_steps);
    solver.solve::<ScoreEvaluator>(&pattern_config, nb_trees);
    
    // Get final results
    let final_score = solver.get_best_score::<ScoreEvaluator>();
    let best_config = solver.get_best_configuration();
    
    println!("\n=== Results ===");
    println!("Initial score: {:.6}", initial_score);
    println!("Final score: {:.6}", final_score);
    println!("Improvement: {:.6}", initial_score - final_score);
    println!("Final configuration has {} trees", best_config.forest.len());
    println!("Bounding box: {:?}", best_config.bounding_box());
    
    // Visualise solution
    println!("\n=== Visualising solution ===");
    if let Err(e) = plot_config(best_config, "solution_backtrack.png") {
        eprintln!("Error plotting configuration: {}", e);
    } else {
        println!("Saved solution plot to solution_backtrack.png");
    }

}
