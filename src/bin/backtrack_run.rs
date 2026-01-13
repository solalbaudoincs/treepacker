use treepacker::collision_motor::christmas_tree::ChristmasTree;
use treepacker::eval::{ScoreEvaluator};
use treepacker::utils::{Paving, PRECISION};
use treepacker::solver::BacktrackingSolver;

#[cfg(feature = "gui")]
use treepacker::gui::TreePackerApp;
#[cfg(feature = "gui")]
use treepacker::live::LiveMessage;
#[cfg(feature = "gui")]
use eframe::NativeOptions;
#[cfg(feature = "gui")]
use std::sync::mpsc;
#[cfg(feature = "gui")]
use std::thread;

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    println!("=== Backtracking Solver ===\n");

    // Parameters
    let nb_trees = 121;
    let max_steps = 50;
    let optimizer_max_iter = 1000;
    let seed = 42;
    
    // Create initial pattern configuration
    println!("Creating initial pattern...");
    let tree = ChristmasTree::new(0.0, 0.0, 291.50);
    let dy = 0.0629;

    let pattern_config = Paving
        ::create_initial_pattern_config(tree, dy, PRECISION);
    
    println!("Initial pattern has {} trees", pattern_config.forest.len());
    
    #[cfg(feature = "gui")]
    {
        // Always run with the GUI live view
        let (tx, rx) = mpsc::channel::<LiveMessage>();

        let pattern_config_for_solver = pattern_config.clone();
        thread::spawn(move || {
            let mut solver = BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);
            solver.pre_allocate(nb_trees);
            solver.set_live_sender(tx);
            solver.solve::<ScoreEvaluator>(&pattern_config_for_solver, nb_trees);
        });

        let native_options = NativeOptions::default();
        let _ = eframe::run_native(
            "Tree Packer - Backtrack Live",
            native_options,
            Box::new(|cc| Ok(Box::new(TreePackerApp::new(cc, Some(rx))))),
        );
    }

    #[cfg(not(feature = "gui"))]
    {
        println!("Running without GUI...");
        let mut solver = BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);
        solver.pre_allocate(nb_trees);
        solver.solve::<ScoreEvaluator>(&pattern_config, nb_trees);
    }
}
