use crate::prelude::Configuration;

mod simulated_annealing;
pub use simulated_annealing::SimulatedAnnealing;
pub trait Heuristic {
    // A heuristic takes a configuration and returns a new (hopefully better) configuration
    fn run(&mut self, config: Configuration) -> Configuration;
}