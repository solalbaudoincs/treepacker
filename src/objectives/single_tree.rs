use crate::eval::{Evaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::Paving;
use crate::objectives::Objective;
use crate::log_info;

#[derive(Clone)]
pub struct SingleTreeLineObjective {
    pub nb_trees: usize,
    pub precision: usize,
}

impl SingleTreeLineObjective {
    pub fn new(nb_trees: usize, precision: usize) -> Self {
        Self {
            nb_trees,
            precision,
        }
    }

    
    fn _evaluate<E: Evaluator>(&self, tree_angle: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let config = Configuration::new(
            vec![ChristmasTree::new(0.0, 0.0, tree_angle)]
            );

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, self.precision);
        
        paving.pave_line(&config);

        let best_line = paving.pool.tree_buffer;
        let mut config = Configuration::new(best_line.clone());

        // 4. Get the score
        let score = E::evaluate(&mut config);
        log_info!("score : {}", score);

        score
    }
}

impl Objective<Vec<f64>> for SingleTreeLineObjective {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 1 {
            panic!("SingleTreeLineObjective expects exactly 1 parameter (tree_angle), got {}", params.len());
        }
        self._evaluate::<E>(params[0])
    }
}