use crate::prelude::*;
use crate::eval::Evaluator;
use crate::utils::{Paving, PRECISION};
use crate::optimizer::Objective;
use crate::log_info;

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
        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();
        
        let config = Paving::
            create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, PRECISION);
        
        paving.pave_line(&config, &mut workspace.config_buffer);


        // 4. Get the score
        let score = E::evaluate(&mut workspace.config_buffer);
        log_info!("score : {}", score);

        score
    }
}

impl Objective<Vec<f64>> for TwoTreeLineObjective {
    fn evaluate<E: Evaluator>(&self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("TwoTreeLineObjective expects exactly 2 parameters (tree_angle, dy) got {}", params.len());
        }
        self._evaluate::<E>(params[0], params[1])
    }
}

/// Objective for optimizing two-trees configuration for a given rectangle dimensions,
/// the dimension is given as in number of trees along width and height.
pub struct SymTwoTreeLayoutObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (usize, usize),
    pub pattern_dimensions_precision: usize,
}

impl SymTwoTreeLayoutObjective {
    pub fn new(
        rectangle_dimensions: (usize, usize),
        pattern_dimensions_precision: usize,
    ) -> Self {
        Self {
            nb_trees: rectangle_dimensions.0 * rectangle_dimensions.1,
            rectangle_dimensions,
            pattern_dimensions_precision,
        }
    }

    
    fn _evaluate<E: Evaluator>(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let config = Paving::
            create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, PRECISION);
        
        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();
        
        paving.pave_rectangle(
            self.rectangle_dimensions.0, self.rectangle_dimensions.1, &config, &mut workspace.config_buffer
        );

        // 4. Get the score
        let score = E::evaluate(&mut workspace.config_buffer);

        score
    }

}

impl Objective<Vec<f64>> for SymTwoTreeLayoutObjective {

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("SymTwoTreeLayoutObjective expects exactly 2 parameters (tree_angle, dy) got {}", params.len());
        }
        self._evaluate::<E>(params[0], params[1])
    }
}

/// Objective for optimizing two-trees configuration for a given rectangle dimensions,
/// the dimension is given as in number of trees along width and height.
pub struct ASymTwoTreeLayoutObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (usize, usize),
    pub pattern_dimensions_precision: usize,
}

impl ASymTwoTreeLayoutObjective {
    pub fn new(
        rectangle_dimensions: (usize, usize),
        pattern_dimensions_precision: usize,
    ) -> Self {
        Self {
            nb_trees: rectangle_dimensions.0 * rectangle_dimensions.1,
            rectangle_dimensions,
            pattern_dimensions_precision,
        }
    }

    
    fn _evaluate<E: Evaluator>(&self, tree_angle: (f64, f64), dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let config = Paving::
            create_initial_pattern_config((tree_angle.0, tree_angle.1 + 180.0), dy, PRECISION);
        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, PRECISION);
        
        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();
        
        paving.pave_rectangle(
            self.rectangle_dimensions.0, self.rectangle_dimensions.1, &config, &mut workspace.config_buffer
        );

        let score = E::evaluate(&mut workspace.config_buffer);
        score
    }

}

impl Objective<Vec<f64>> for ASymTwoTreeLayoutObjective {

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>) -> f64 {
        if params.len() != 3 {
            panic!("ASymTwoTreeLayoutObjective expects exactly 3 parameters (tree_angle, dy) got {}", params.len());
        }
        self._evaluate::<E>((params[0], params[1]), params[2])
    }
}