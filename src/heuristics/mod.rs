use crate::prelude::Configuration;

mod simulated_annealing;
pub use simulated_annealing::SimulatedAnnealing;

mod bayesian_optimizer;
pub use bayesian_optimizer::BayesianOptimizer;

mod simplex_opt;
pub use simplex_opt::SimplexOptimizer;

pub trait Heuristic {
    // A heuristic takes a configuration and returns a new (hopefully better) configuration
    fn run(&mut self, config: Configuration) -> Configuration;
}

pub trait Optimizer {
    // An optimizer takes a parameter space and a scoring function, and returns the best parameters found
    fn optimize<F>(&self, angle_ranges: &(f64, f64), y_ranges: &(f64, f64), objective_fn: F) -> (Vec<f64>, f64);
}