use egobox_ego::EgorBuilder;
use ndarray::{array, Array2, ArrayView2};

use crate::optimizers::{Optimizer, ObjectiveFn};

/// Generic wrapper for objective functions to work with BayesianOptimizer
pub struct BayesianObjective<P, F>
where
    F: ObjectiveFn<P>,
{
    objective_fn: F,
}

impl<P, F> BayesianObjective<P, F>
where
    F: ObjectiveFn<P>,
{
    pub fn new(objective_fn: F) -> Self {
        Self { objective_fn }
    }

    pub fn score(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));

        for (i, row) in x.outer_iter().enumerate() {
            
            let score = self.evaluate(tree_angle, dy);
            results[[i, 0]] = score;
        }
        
        results
    }

    fn evaluate(&self, params: P) -> f64 {
        (self.objective_fn)(params)
    }
}

impl<P, F> Clone for BayesianObjective<P, F>
where
    F: ObjectiveFn<P> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            objective_fn: self.objective_fn.clone(),
        }
    }
}

pub struct BayesianOptimizer {
    pub max_iterations: usize,
    pub seed: u64,
}

impl BayesianOptimizer {
    pub fn new(max_iterations: usize, seed: u64) -> Self {
        Self {
            max_iterations,
            seed,
        }
    }

    /// Optimizes the provided objective over the given search space ranges.
    ///
    /// # Arguments
    ///
    /// * `tree_angle_ranges` - Bounds for tree angle parameter [min, max]
    /// * `config_angle_ranges` - Bounds for config angle parameter [min, max]
    /// * `y_ranges` - Bounds for y parameter [min, max]
    /// * `objective_fn` - Function to minimize taking (tree_angle, config_angle, y) and returning a score
    ///
    /// # Returns
    ///
    /// A tuple containing `(best_params, best_cost)`.
    fn optimize<P, F>(
        &self,
        ranges : &(P, P),
        objective_fn: F,
    ) -> (P, f64)
    where
        F: ObjectiveFn<P>,
    {
        // Construire les bounds: chaque ligne est [min, max] pour un paramètre
        let xlimits = array![
            [tree_angle_ranges.0, tree_angle_ranges.1],
            [dy_ranges.0, dy_ranges.1],
            [dy_ranges.0, dy_ranges.1]
        ];

        let problem = BayesianObjective::new(objective_fn);

        // Construire et exécuter l'optimisation
        let result = EgorBuilder::optimize(|x: &ArrayView2<f64>| problem.score(x))
            .configure(|config| {
                config
                    .max_iters(self.max_iterations)
                    .seed(self.seed)
            })
            .min_within(&xlimits)
            .expect("Egor configured")
            .run()
            .expect("Egor optimization");

        println!("Best position: {:?}", result.x_opt);
        println!("Best value: {:?}", result.y_opt);

        ((result.x_opt[0], result.x_opt[1]), result.y_opt[0])
    }
}

impl Optimizer for BayesianOptimizer {
    fn optimize<P, F>(
        &self,
        ranges: &(P, P),
        objective_fn: F,
    ) -> (P, f64)
    where
        F: ObjectiveFn<P>,
    {
        self.optimize(
            ranges,
            objective_fn,
        )
    }
}