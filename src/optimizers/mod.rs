mod bayesian;
pub use bayesian::{BayesianOptimizer, BayesianObjective};

mod simplex;
pub use simplex::SimplexOptimizer;

pub trait Optimizer {
    // An optimizer takes a parameter space and a scoring function, and returns the best parameters found
    fn optimize<F>(
        &self, 
        tree_angle_ranges: (f64, f64), 
        dy_ranges: (f64, f64), 
        objective_fn: F
    ) -> ((f64, f64), f64)
    where
        F: Fn(f64, f64) -> f64;
}