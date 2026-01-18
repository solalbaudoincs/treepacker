use treepacker::log_info;
use treepacker::prelude::Configuration;
use treepacker::submission_io::submission::Submission;
use treepacker::utils::{PRECISION, Paving};

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    //Best Angle: 291.50, Best DY: 0.0629, Score: 17.229657

    // Create the two trees configuration with given parameters
    // let tree0 = ChristmasTree::new(1.536129, 1.806711, 68.22);
    // let tree1 = ChristmasTree::new(0.611968, 1.870685, 248.21);

    // let dy = tree0.center_y - tree1.center_y;

    let tree_angle = 291.50;
    let dy = 0.0629;

    let two_trees_config =
        Paving::create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

    log_info!("Created two-trees configuration");
    log_info!("Tree 0: {}", two_trees_config.forest[0]);
    log_info!("Tree 1: {}", two_trees_config.forest[1]);

    log_info!("\n=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

    // Use this two-trees config to create rectangles for all tree counts
    for nb_trees in 2..=201 {
        if nb_trees % 10 == 0 || nb_trees == 8 {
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

        if nb_trees <= 10 || nb_trees % 10 == 0 {
            log_info!("Paved configuration for {} trees.", nb_trees);
            log_info!("Number of trees in config: {}", config.forest.len());
        }

        all_configs.push(config);
    }

    // Save all configurations to submission
    log_info!("\n=== Saving submission ===");
    let mut submission = Submission::new(all_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        log_info!("Saved result to submission.csv");
    }
}
