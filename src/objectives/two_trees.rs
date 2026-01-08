use crate::eval::{AreaEvaluator, Evaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::Paving;
use crate::objectives::Objective;

#[derive(Clone)]
pub struct TwoTreeLineObjective {
    pub nb_trees: usize,
    pub precision: usize,
    pub evaluator: AreaEvaluator,
}

impl TwoTreeLineObjective {
    pub fn new(nb_trees: usize, precision: usize, evaluator: AreaEvaluator) -> Self {
        Self {
            nb_trees,
            precision,
            evaluator,
        }
    }

    
    fn _evaluate(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree1, dy, self.precision);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, self.precision);
        
        paving.pave_line(&config);

        let line = paving.pool.tree_buffer;
        let mut config = Configuration::new(line.clone());

        // 4. Get the score
        let score = self.evaluator.evaluate(&mut config);
        println!("score : {}", score);

        score
    }
}

impl Objective<(f64, f64)> for TwoTreeLineObjective {
    fn evaluate(&mut self, params: (f64, f64)) -> f64 {
        self._evaluate(params.0, params.1)
    }
}

/// Objective for optimizing two-trees configuration for a given rectangle dimensions,
/// the dimension is given as in number of trees along width and height.
#[derive(Clone)]
pub struct TwoTreeLayoutObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (usize, usize),
    pub precision: usize,
    pub pattern_dimensions_precision: usize,
    pub evaluator: AreaEvaluator,
}

impl TwoTreeLayoutObjective {
    pub fn new(
        rectangle_dimensions: (usize, usize),
        precision: usize,
        pattern_dimensions_precision: usize,
        evaluator: AreaEvaluator,
    ) -> Self {
        Self {
            nb_trees: rectangle_dimensions.0 * rectangle_dimensions.1,
            rectangle_dimensions,
            precision,
            pattern_dimensions_precision: pattern_dimensions_precision,
            evaluator,
        }
    }

    
    fn _evaluate(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree1,  dy, self.precision);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, self.precision);
        
        paving.pave_rectangle(
            self.rectangle_dimensions.0, self.rectangle_dimensions.1, &config
        );
        
        // 4. Get the score
        let mut rectangle_config = paving.pool.config_buffer;

        let score = self.evaluator.evaluate(&mut rectangle_config);

        println!("score : {}", score);

        score
    }

}

impl Objective<(f64, f64)> for TwoTreeLayoutObjective {

    fn evaluate(&mut self, params: (f64, f64)) -> f64 {
        self._evaluate(params.0, params.1)
    }
}

/// Objective for optimizing two-trees configuration for a given rectangle dimensions, 
/// the configuration must fit the most trees exactly in the given rectangle dimensions.
/// The dimension is given as width and height in float.
#[derive(Clone)]
pub struct TwoTreeRectangleObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (f64, f64),
    pub precision: usize,
    pub pattern_dimensions_precision: usize,
    pub penalty: f64,
    pub evaluator: AreaEvaluator,
}

impl TwoTreeRectangleObjective {
    pub fn new(
        nb_trees: usize,
        rectangle_dimensions: (f64, f64),
        precision: usize,
        pattern_dimensions_precision: usize,
        penalty: f64,
        evaluator: AreaEvaluator,
    ) -> Self {
        Self {
            nb_trees,
            rectangle_dimensions,
            precision,
            pattern_dimensions_precision,
            penalty,
            evaluator,
        }
    }

    fn _evaluate(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree1,  dy, self.precision);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new(self.nb_trees, self.precision);
        
        let placed_trees = paving.pave_exact_rectangle(
            self.rectangle_dimensions.0, self.rectangle_dimensions.1, &config,
        );
        
        // 4. Get the score
        let mut rectangle_config = paving.pool.config_buffer;

        let score = self.evaluator.evaluate(&mut rectangle_config);

        if placed_trees < self.nb_trees {
            println!("Only placed {}/{} trees, penalizing score.", placed_trees, self.nb_trees);
            // Penalize the score if not all trees were placed
            score + self.penalty * ((self.nb_trees - placed_trees) as f64)
        } else {
            println!("score : {}", score);
            score
        }
    }

}

impl Objective<(f64, f64)> for TwoTreeRectangleObjective {
    fn evaluate(&mut self, params: (f64, f64)) -> f64 {
        self._evaluate(params.0, params.1)
    }
}
