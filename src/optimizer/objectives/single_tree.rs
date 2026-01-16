use crate::prelude::*;
use crate::eval::Evaluator;
use crate::utils::Paving;
use crate::optimizer::objectives::Objective;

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

        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();
        
        paving.pave_line(&config, &mut workspace.config_buffer);

        let score = E::evaluate(&mut workspace.config_buffer);

        score
    }
}

impl Objective<Vec<f64>> for SingleTreeLineObjective {
    fn evaluate<E: Evaluator>(&self, params: Vec<f64>) -> f64 {
        if params.len() != 1 {
            panic!("SingleTreeLineObjective expects exactly 1 parameter (tree_angle), got {}", params.len());
        }
        self._evaluate::<E>(params[0])
    }
}