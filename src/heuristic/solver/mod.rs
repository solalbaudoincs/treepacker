use crate::eval::Evaluator;
use crate::heuristic::init::Initializer;
use crate::heuristic::neighborhood::Neighborhood;
use crate::prelude::Configuration;

mod sa_solver;
pub use sa_solver::SimulatedAnnealingSolver;

pub trait Solver<N: Neighborhood, I: Initializer> {
    fn solve<E: Evaluator>(&mut self, neighborhood: N) -> Vec<Configuration>;
}
