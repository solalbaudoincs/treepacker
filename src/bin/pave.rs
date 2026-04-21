//! Fast paving driver using hand-tuned two-tree parameters.
//!
//! Builds the symmetric two-tree pattern from hard-coded `(angle, dy)`
//! parameters and pavés square configurations for every tree count in
//! `2..=201`. See `optimize_paving` for the variant that first optimises
//! the pattern parameters with CMA-ES.

use treepacker::log_info;
use treepacker::prelude::Configuration;
use treepacker::submission_io::submission::Submission;
use treepacker::utils::{PRECISION, Paving};

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    // Best hand-tuned two-tree pattern, found with CMA-ES.
    let tree_angle = 291.50;
    let dy = 0.0629;

    let two_trees_config =
        Paving::create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

    log_info!("Created two-trees configuration");
    log_info!("Tree 0: {}", two_trees_config.forest[0]);
    log_info!("Tree 1: {}", two_trees_config.forest[1]);

    log_info!("=== Creating rectangles for all tree counts ===");

    let mut all_configs = Vec::new();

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
            log_info!(
                "Paved configuration for {} trees ({} placed).",
                nb_trees,
                config.forest.len()
            );
        }

        all_configs.push(config);
    }

    log_info!("=== Saving submission ===");
    let mut submission = Submission::new(all_configs);
    if let Err(e) = submission.save_csv("submission.csv") {
        eprintln!("Error saving CSV: {}", e);
    } else {
        log_info!("Saved result to submission.csv");
    }
}
