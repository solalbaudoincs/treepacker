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

    println!("Starting paving solver for 150 trees...");

    let nb_trees = 150;
    let mut solver = PavingSolver::new(two_trees.clone(), nb_trees, eval.clone(), 10);
    solver.solve_best_rectangle();

    println!("Solver finished.");

    let best_config = solver.pool.config_buffer.clone();
    
    let mut submission = Submission::new(vec![best_config.clone()]);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        println!("Saved result to submission.csv");
    }

    // Print stats
    if !best_config.forest.is_empty() {
        let (w, h) = best_config.bounding_box_dimensions();
        let score = w.max(h).powi(2) / nb_trees as f64;
        println!("Config ({} trees): {} x {}, score: {}", best_config.forest.len(), w, h, score);
    }
}
