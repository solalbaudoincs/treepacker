use crate::eval::Evaluator;
use crate::init::Initializer;
use crate::neighborhood::Neighborhood;
use crate::prelude::Configuration;

pub trait Solver<E: Evaluator, N: Neighborhood, I: Initializer> {
    fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration>;
}

mod sa_solver;
pub use sa_solver::SimulatedAnnealingSolver;

mod backtrack;
pub use backtrack::BacktrackingSolver;