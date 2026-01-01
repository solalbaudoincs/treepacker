use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::collision_motor::configuration::Configuration;
use treepacker::eval::ScoreEvaluator;
use treepacker::solver::paving::PavingSolver;
use treepacker::submission_io::submission::Submission;

fn main() {
    let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
    // Tree 2 from request: 002_1,s0.351000,s0.800000,s180.000000
    let t2 = ChristmasTree::new(0.351, 0.8, 180.0);

    let two_trees = Configuration::new(vec![t1, t2]);
    let eval = ScoreEvaluator {};

    let mut solver = PavingSolver::new(200, two_trees, eval, 10);

    println!("Starting paving solver...");

    // Solve for each size up to 200
    for i in 1..=100 {
        solver.solve(i);
    }

    println!("Solver finished.");

    // Save best_config_buffer to submission.csv
    // The pool has a vector of configurations.
    let best_configs = solver.pool.best_config_buffer.clone();

    let mut submission = Submission::new(best_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        println!("Saved result to submission.csv");
    }

    // Print stats for the largest valid one
    if let Some(best) = solver.pool.best_config_buffer.last() {
        if !best.forest.is_empty() {
            let (w, h) = best.bounding_box_dimensions();
            println!("Max Config ({} trees): {} x {}", best.forest.len(), w, h);
        }
    }
}
