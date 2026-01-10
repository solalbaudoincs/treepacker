use crate::eval::{Evaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::{Paving, PRECISION};
use crate::objectives::Objective;
use crate::log_info;

#[derive(Clone)]
pub struct TwoTreeLineObjective {
    pub nb_trees: usize,
}

impl TwoTreeLineObjective {
    pub fn new(nb_trees: usize) -> Self {
        Self {
            nb_trees,
        }
    }

    fn _evaluate<E: Evaluator>(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree1, dy, PRECISION);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, PRECISION);
        
        paving.pave_line(&config);

        let line = paving.pool.tree_buffer;
        let mut config = Configuration::new(line.clone());

        // 4. Get the score
        let score = E::evaluate(&mut config);
        log_info!("score : {}", score);

        score
    }
}

impl Objective<Vec<f64>> for TwoTreeLineObjective {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("TwoTreeLineObjective expects exactly 2 parameters (tree_angle, dy) got {}", params.len());
        }
        self._evaluate::<E>(params[0], params[1])
    }
}

/// Objective for optimizing two-trees configuration for a given rectangle dimensions,
/// the dimension is given as in number of trees along width and height.
#[derive(Clone)]
pub struct TwoTreeLayoutObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (usize, usize),
    pub pattern_dimensions_precision: usize,
}

impl TwoTreeLayoutObjective {
    pub fn new(
        rectangle_dimensions: (usize, usize),
        pattern_dimensions_precision: usize,
    ) -> Self {
        Self {
            nb_trees: rectangle_dimensions.0 * rectangle_dimensions.1,
            rectangle_dimensions,
            pattern_dimensions_precision: pattern_dimensions_precision,
        }
    }

    
    fn _evaluate<E: Evaluator>(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree1,  dy, PRECISION);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, PRECISION);
        
        paving.pave_rectangle(
            self.rectangle_dimensions.0, self.rectangle_dimensions.1, &config
        );
        
        // 4. Get the score
        let mut rectangle_config = paving.pool.config_buffer;

        let score = E::evaluate(&mut rectangle_config);

        log_info!("score : {}", score);

        score
    }

}

impl Objective<Vec<f64>> for TwoTreeLayoutObjective {

    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("TwoTreeLayoutObjective expects exactly 2 parameters (tree_angle, dy) got {}", params.len());
        }
        self._evaluate::<E>(params[0], params[1])
    }
}
