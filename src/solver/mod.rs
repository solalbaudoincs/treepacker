use crate::eval::Evaluator;
use crate::init::Initializer;
use crate::neighborhood::Neighborhood;
use crate::prelude::Configuration;

pub trait Solver<N: Neighborhood, I: Initializer> {
    fn solve<E: Evaluator>(&mut self, neighborhood: N) -> Vec<Configuration>;
}

mod sa_solver;
pub use sa_solver::SimulatedAnnealingSolver;

mod backtrack;
pub use backtrack::BacktrackingSolver;