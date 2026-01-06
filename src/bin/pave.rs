use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::utils::Paving;
use treepacker::submission_io::submission::Submission;

fn main() {
    let precision = 6;
    let pattern_dimensions_precision = 10;

    //Best Angle: 291.50, Best DY: 0.0629, Score: 17.229657

    // Create the two trees configuration with given parameters
    // let tree0 = ChristmasTree::new(1.536129, 1.806711, 68.22);
    // let tree1 = ChristmasTree::new(0.611968, 1.870685, 248.21);

    // let dy = tree0.center_y - tree1.center_y;

    let tree1 = ChristmasTree::new(0.0, 0.0, 291.50);
    let dy = 0.0629;

    let two_trees_config = Paving::create_initial_two_trees_config(tree1, dy, precision);

    println!("Created two-trees configuration");
    println!("Tree 0: {}", two_trees_config.forest[0]);
    println!("Tree 1: {}", two_trees_config.forest[1]);

    println!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 || nb_trees == 8 {
            println!("Processing {} trees...", nb_trees);
        }
        
        let mut solver = Paving::new(
            two_trees_config.clone(), nb_trees, precision, Some(pattern_dimensions_precision)
        );
        solver.pave_optimal_square();
        
        if nb_trees <= 10 || nb_trees % 10 == 0 {
            println!("Paved configuration for {} trees.", nb_trees);
            println!("Number of trees in config: {}", solver.pool.config_buffer.forest.len());
        }

        all_configs.push(solver.pool.config_buffer.clone());
    }

    // Save all configurations to submission
    println!("\n=== Saving submission ===");
    let mut submission = Submission::new(all_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        println!("Saved result to submission.csv");
    }
}
