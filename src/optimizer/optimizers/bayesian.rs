use egobox_ego::EgorBuilder;
use ndarray::{Array2, ArrayView2};

use crate::optimizer::optimizers::Optimizer;
use crate::optimizer::objectives::Objective;
use crate::eval::Evaluator;

#[derive(Clone)]
pub struct BayesianObjective<'a, O>
where
    O: Objective<Vec<f64>>,
{
    objective: &'a O,
}

impl<'a, O> BayesianObjective<'a, O>
where
    O: Objective<Vec<f64>>,
{
    pub fn new(objective: &'a O) -> Self {
        Self { 
            objective,
        }
    }

    pub fn score<E: Evaluator>(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));

        for (i, row) in x.outer_iter().enumerate() {
            let params: Vec<f64> = row.to_vec();
            let score = self.objective.evaluate::<E>(params);
            results[[i, 0]] = score;
        }
        
        results
    }
}

pub struct BayesianOptimizer {
    pub max_iterations: usize,
    pub seed: u64,
}

fn maybe_silence_egobox_logs() {
    // egobox_ego appears to initialize its own logging (tracing) internally.
    // Setting these env vars *before* running the solver is the most reliable way
    // to keep it quiet without impacting our own println-based macros.
    //
    // If the user already provided settings, do not override.
    if std::env::var_os("RUST_LOG").is_none() {
        // Rust 2024: mutating process environment is `unsafe` (data race potential).
        unsafe { std::env::set_var("RUST_LOG", "egobox_ego=warn") };
    }
    if std::env::var_os("EGOBOX_LOG").is_none() {
        unsafe { std::env::set_var("EGOBOX_LOG", "false") };
    }
}

impl BayesianOptimizer {
    pub fn new(max_iterations: usize, seed: u64) -> Self {
        Self {
            max_iterations,
            seed,
        }
    }
}

impl Optimizer<f64> for BayesianOptimizer {
    fn optimize<E, Obj>(
        &self,
        ranges: &[(f64, f64)],
        objective: &Obj,
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<f64>>,
    {
        maybe_silence_egobox_logs();

        // Construire les bounds: chaque ligne est [min, max] pour un paramètre
        let xlimits = Array2::from_shape_fn((ranges.len(), 2), |(i, j)| {
            if j == 0 {
                ranges[i].0
            } else {
                ranges[i].1
            }
        });

        let problem = BayesianObjective::new(objective);

        // Construire et exécuter l'optimisation
        let result = EgorBuilder::optimize(|x: &ArrayView2<f64>| problem.score::<E>(x))
            .configure(|config| {
                config
                    .max_iters(self.max_iterations)
                    .seed(self.seed)
            })
            .min_within(&xlimits)
            .expect("Egor configured")
            .run()
            .expect("Egor optimization");

        let result_x = result.x_opt.to_vec();
        let result_y = result.y_opt[0];

        (result_x, result_y)
    }
}