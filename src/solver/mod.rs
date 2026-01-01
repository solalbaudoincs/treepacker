use crate::init::Initializer;
use crate::prelude::{Configuration};
use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;

pub trait Solver<E : Evaluator, N : Neighborhood, I : Initializer> {
    fn solve(&mut self, eval : E, neighborhood: N, initializer: I, ns: Vec<usize>) -> Vec<Configuration>;
}


mod sa_solver;
pub use sa_solver::SimulatedAnnealingSolver;