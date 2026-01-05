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
}

impl Objective for TwoTreeLineObjective {

    fn evaluate(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_two_trees_config(tree1, dy, self.precision);

        // 3. Create Paving and solve
        let mut solver = Paving::
            new(config, self.nb_trees, self.precision);
        
        solver.pave_line();

        let best_line = solver.pool.line_buffer;
        let mut best_config = Configuration::new(best_line.clone());

        // 4. Get the score
        let score = self.evaluator.evaluate(&mut best_config);

        if score.is_finite() {
            score
        } else {
            1000.0
        }
    }
}


#[derive(Clone)]
pub struct TwoTreeRectangleObjective {
    pub nb_trees: usize,
    pub rectangle_dimensions: (usize, usize),
    pub precision: usize,
    pub evaluator: AreaEvaluator,
}

impl TwoTreeRectangleObjective {
    pub fn new(
        rectangle_dimensions: (usize, usize),
        precision: usize,
        evaluator: AreaEvaluator,
    ) -> Self {
        Self {
            nb_trees: rectangle_dimensions.0 * rectangle_dimensions.1,
            rectangle_dimensions,
            precision,
            evaluator,
        }
    }
}

impl Objective for TwoTreeRectangleObjective {

    fn evaluate(&self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_two_trees_config(tree1,  dy, self.precision);

        // 3. Create Paving and solve
        let mut solver = Paving::
            new(config, self.nb_trees, self.precision);
        
        solver.pave_rectangle(self.rectangle_dimensions.0, self.rectangle_dimensions.1);
        
        // 4. Get the score
        let mut rectangle_config = solver.pool.config_buffer;

        let score = self.evaluator.evaluate(&mut rectangle_config);

        if score.is_finite() {
            println!("score is finite: {}", score);
            score
        } else {
            println!("score is infinite");
            1000.0
        }
    }
}