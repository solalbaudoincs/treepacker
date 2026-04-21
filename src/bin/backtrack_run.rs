//! Backtracking solver driver.
//!
//! Builds an initial symmetric multi-pattern configuration with CMA-ES, then
//! runs [`BacktrackingSolver`] to iteratively insert / remove trees to
//! minimise the bounding-square score. A GUI shows the live search when the
//! `gui` feature is enabled.

use treepacker::eval::ScoreEvaluator;
use treepacker::log_info;
use treepacker::optimizer::backtrack::BacktrackingSolver;
use treepacker::prelude::{ANGLE_RANGE, DY_RANGE};

#[cfg(feature = "gui")]
use eframe::NativeOptions;
#[cfg(feature = "gui")]
use std::sync::mpsc;
#[cfg(feature = "gui")]
use std::thread;
#[cfg(feature = "gui")]
use treepacker::prelude::LiveMessage;
#[cfg(feature = "gui")]
use treepacker::visualisation::TreePackerApp;

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    log_info!("=== Backtracking Solver ===");

    let nb_trees = 65;
    let max_steps = 50;
    let optimizer_max_iter = 10000;
    let seed = 42;
    let nb_separators = 2;

    let ranges = vec![ANGLE_RANGE, DY_RANGE];

    #[cfg(feature = "gui")]
    {
        let (tx, rx) = mpsc::channel::<LiveMessage>();

        thread::spawn(move || {
            let mut solver =
                BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);
            solver.set_live_sender(tx);

            let mut initializer = treepacker::optimizer::init::SymPatternInit::new(
                optimizer_max_iter,
                ranges.clone(),
                nb_separators,
            );

            let mut init_objective =
                treepacker::optimizer::objectives::HorizontalMultiPatternObjective::new(
                    vec![0; nb_separators],
                    vec![0; nb_separators],
                    true,
                );

            let insert_objective =
                treepacker::optimizer::objectives::ExactSolution::new(nb_trees, 10000, 1.0);

            let optimizer =
                treepacker::optimizer::optimizers::CmaesOptimizer::new(optimizer_max_iter);

            let mut strategy =
                treepacker::optimizer::insertion::irregular_insertion::IrregularInsertion {
                    optimizer,
                };

            solver.run::<ScoreEvaluator, _, _, _, _>(
                &mut initializer,
                &mut init_objective,
                &insert_objective,
                &mut strategy,
                nb_trees,
            );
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
        log_info!("Running without GUI...");
        let mut solver =
            BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);

        let mut initializer = treepacker::optimizer::init::SymPatternInit::new(
            optimizer_max_iter,
            ranges.clone(),
            nb_separators,
        );

        let mut init_objective =
            treepacker::optimizer::objectives::HorizontalMultiPatternObjective::new(
                vec![0; nb_separators],
                vec![0; nb_separators],
                true,
            );

        let insert_objective =
            treepacker::optimizer::objectives::ExactSolution::new(nb_trees, 10000, 1.0);

        let optimizer = treepacker::optimizer::optimizers::CmaesOptimizer::new(optimizer_max_iter);

        let mut strategy =
            treepacker::optimizer::insertion::irregular_insertion::IrregularInsertion { optimizer };

        solver.run::<ScoreEvaluator, _, _, _, _>(
            &mut initializer,
            &mut init_objective,
            &insert_objective,
            &mut strategy,
            nb_trees,
        );
    }
}
