use treepacker::eval::ScoreEvaluator;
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

    println!("=== Backtracking Solver ===\n");

    // Parameters
    let nb_trees = 65;
    let max_steps = 50;
    let optimizer_max_iter = 10000;
    let seed = 42;
    let nb_separators = 2;

    let ranges = vec![ANGLE_RANGE, DY_RANGE];
    // Create initial pattern configuration
    // println!("Creating initial pattern...");
    // let tree_angle = 291.50;
    // let dy = 0.0629;

    #[cfg(feature = "gui")]
    {
        // Always run with the GUI live view
        let (tx, rx) = mpsc::channel::<LiveMessage>();

        thread::spawn(move || {
            let mut solver =
                BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);
            solver.set_live_sender(tx);

            // Setup
            let inner_init = treepacker::optimizer::init::SymPatternInit::new(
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

            // Note: We use the struct directly as BacktrackingSolver supports generic Initializer
            // We do not wrap it in InitializerEnum unless necessary for other reasons.
            // But previous code used InitializerEnum. wrapper::BacktrackingSolver expects I: Initializer.
            // SymPatternInit implements Initializer.
            let mut initializer = inner_init;

            // Insertion: "Exact Insert" -> IrregularInsertion with ExactSolution
            // ExactSolution needs the total number of trees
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
        println!("Running without GUI...");
        let mut solver =
            BacktrackingSolver::new(nb_trees, max_steps, 1.0, optimizer_max_iter, seed);

        // Setup
        let inner_init = treepacker::optimizer::init::SymPatternInit::new(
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

        let mut initializer = inner_init;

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
