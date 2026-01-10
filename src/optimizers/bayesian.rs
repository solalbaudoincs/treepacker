use egobox_ego::EgorBuilder;
use ndarray::{Array2, ArrayView2};
use crate::log_info;

use crate::optimizers::{Optimizer, ImprovementOptimizer};
use crate::objectives::{ImprovementObjective, Objective};
use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone)]
pub struct BayesianObjective<O>
where
    O: Objective<Vec<f64>> + Clone,
{
    objective: O,
}

impl<O> BayesianObjective<O>
where
    O: Objective<Vec<f64>> + Clone,
{
    pub fn new(objective: O) -> Self {
        Self { 
            objective,
        }
    }

    pub fn score<E: Evaluator>(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));
        let mut obj = self.objective.clone();

        for (i, row) in x.outer_iter().enumerate() {
            let params: Vec<f64> = row.to_vec();
            let score = obj.evaluate::<E>(params);
            results[[i, 0]] = score;
        }
        
        results
    }
}

pub struct BayesianOptimizer<Obj> {
    pub max_iterations: usize,
    pub seed: u64,
    pub objective: Obj,
}

impl<Obj> BayesianOptimizer<Obj> {
    pub fn new(max_iterations: usize, seed: u64, objective: Obj) -> Self {
        Self {
            max_iterations,
            seed,
            objective,
        }
    }
}

impl<Obj: Objective<Vec<f64>> + Clone> Optimizer for BayesianOptimizer<Obj> {
    fn optimize<E>(
        &self,
        ranges: &[(f64, f64)],
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
    {
        // Construire les bounds: chaque ligne est [min, max] pour un paramètre
        let xlimits = Array2::from_shape_fn((ranges.len(), 2), |(i, j)| {
            if j == 0 {
                ranges[i].0
            } else {
                ranges[i].1
            }
        });

        let problem = BayesianObjective::new(self.objective.clone());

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

        log_info!("Best position: {:?}", result.x_opt);
        log_info!("Best value: {:?}", result.y_opt);

        let result_x = result.x_opt.to_vec();
        let result_y = result.y_opt[0];

        (result_x, result_y)
    }
}

impl<Obj> ImprovementOptimizer for BayesianOptimizer<Obj> 
where
    Obj: ImprovementObjective,
{
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.objective.set_nb_trees_to_add(nb);
    }
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.objective.set_base_configuration(config);
    }
}