use egobox_ego::EgorBuilder;
use ndarray::{array, Array2, ArrayView2};

pub struct BayesianOptimizer {
    pub max_iterations: usize,
    pub seed: u64,
}

impl BayesianOptimizer {
    /// Create a new BayesianOptimizer
    pub fn new(max_iterations: usize, seed: u64) -> Self {
        Self { max_iterations, seed }
    }

    /// Optimizes the provided objective over the given search space ranges.
    ///
    /// # Arguments
    ///
    /// * `angle_ranges` - Bounds for angle parameter [min, max]
    /// * `y_ranges` - Bounds for y parameter [min, max]
    /// * `objective_fn` - Function to minimize taking (angle, y) and returning a score
    ///
    /// # Returns
    ///
    /// A tuple containing `(best_params, best_cost)`.
    pub fn optimize<F>(
        &self,
        angle_ranges: (f64, f64),
        y_ranges: (f64, f64),
        objective_fn: F,
    ) -> (Vec<f64>, f64)
    where
        F: Fn(&ArrayView2<f64>) -> Array2<f64> + Clone + Sync + Send + 'static,
    {
        // Construire les bounds: chaque ligne est [min, max] pour un paramètre
        let xlimits = array![
            [angle_ranges.0, angle_ranges.1],
            [y_ranges.0, y_ranges.1]
        ];

        // Construire et exécuter l'optimisation
        let result = EgorBuilder::optimize(objective_fn)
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

        (result.x_opt.to_vec(), result.y_opt[0])
    }
}
