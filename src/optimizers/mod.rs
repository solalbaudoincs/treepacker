mod bayesian;
pub use bayesian::{BayesianOptimizer, BayesianObjective};

mod simplex;
pub use simplex::SimplexOptimizer;

pub trait ObjectiveFn<P> : Fn(P) -> f64 {}

pub trait Optimizer {
    // An optimizer takes a parameter space and a scoring function, and returns the best parameters found
    fn optimize<P, F>(
        &self, 
        ranges: &(P, P),
        objective_fn: F
    ) -> (P, f64)
    where
        F: ObjectiveFn<P>;
}
