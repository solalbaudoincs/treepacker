use egobox_ego::EgorBuilder;
use ndarray::{Array2, ArrayView2};

use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::optimizer::optimizers::Optimizer;
use crate::prelude::Configuration;

use rayon::prelude::*;
use std::any::Any;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct BayesianObjective<'a, O>
where
    O: Objective<Vec<f64>>,
{
    objective: &'a O,
    pool: &'a Mutex<Box<dyn Any + Send>>, // Pool is now generic container
}

impl<'a, O> BayesianObjective<'a, O>
where
    O: Objective<Vec<f64>>,
{
    pub fn new(objective: &'a O, pool: &'a Mutex<Box<dyn Any + Send>>) -> Self {
        Self { objective, pool }
    }

    pub fn score<E: Evaluator>(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));

        // 1. Acquire pool lock
        let mut any_pool_guard = self.pool.lock().unwrap();

        // 2. Downcast to the specific vector type for this objective
        let pool_guard = any_pool_guard
            .downcast_mut::<Vec<O::Context>>()
            .expect("Bayesian pool type mismatch: expected Vec<O::Context>");

        if pool_guard.len() < x.nrows() {
            pool_guard.resize_with(x.nrows(), || O::Context::default());
        }

        // 3. Parallel Evaluation
        let scores: Vec<f64> = x
            .axis_iter(ndarray::Axis(0))
            .into_par_iter()
            .zip(pool_guard.par_iter_mut())
            .map(|(row, ctx)| {
                let params: Vec<f64> = row.to_vec();
                self.objective.evaluate::<E>(params, ctx)
            })
            .collect();

        // Copy scores to results
        for (i, score) in scores.into_iter().enumerate() {
            results[[i, 0]] = score;
        }

        results
    }
}

pub struct BayesianOptimizer {
    pub max_iterations: usize,
    pub seed: u64,
    pub pool: Arc<Mutex<Box<dyn Any + Send>>>,
}

fn maybe_silence_egobox_logs() {
    if std::env::var_os("RUST_LOG").is_none() {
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
            // Default init with *something* (e.g. empty Vec of Configuration),
            // but optimize() will overwrite it if type doesn't match.
            // Box::new(Vec::<Configuration>::new()) is safe default.
            pool: Arc::new(Mutex::new(Box::new(Vec::<Configuration>::new()))),
        }
    }
}

impl Optimizer<f64> for BayesianOptimizer {
    fn optimize<E, Obj>(&self, ranges: &[(f64, f64)], objective: &Obj) -> (Vec<f64>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<f64>>,
    {
        maybe_silence_egobox_logs();

        // 0. Ensure pool is initialized with correct type for this Objective
        {
            let mut pool_guard = self.pool.lock().unwrap();
            if !pool_guard.is::<Vec<Obj::Context>>() {
                *pool_guard = Box::new(Vec::<Obj::Context>::new());
            }
        }

        // 1. Define bounds
        let xlimits = Array2::from_shape_vec(
            (ranges.len(), 2),
            ranges.iter().flat_map(|(l, u)| vec![*l, *u]).collect(),
        )
        .unwrap();

        // 2. Wrap objective
        let bayes_obj = BayesianObjective::new(objective, &self.pool);

        // Construire et exécuter l'optimisation
        let result = EgorBuilder::optimize(|x: &ArrayView2<f64>| bayes_obj.score::<E>(x))
            .configure(|config| config.max_iters(self.max_iterations).seed(self.seed))
            .min_within(&xlimits)
            .expect("Egor configured")
            .run()
            .expect("Egor optimization");

        let result_x = result.x_opt.to_vec();
        let result_y = result.y_opt[0];

        (result_x, result_y)
    }
}
