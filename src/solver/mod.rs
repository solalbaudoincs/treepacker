use crate::eval::Evaluator;
use crate::init::Initializer;
use crate::neighborhood::Neighborhood;
use crate::prelude::Configuration;

pub trait Solver<E: Evaluator, N: Neighborhood, I: Initializer> {
    fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration>;
}

mod sa_solver;
pub use sa_solver::SimulatedAnnealingSolver;

// mod greedy_dp_solver;
// pub use greedy_dp_solver::GreedyDPSolver;

pub mod paving;
pub use paving::PavingSolver;

pub mod two_tree_objective;
pub use two_tree_objective::TwoTreeLineObjective;