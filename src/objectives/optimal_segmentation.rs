use crate::eval::{Evaluator, ScoreEvaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::Paving;
use crate::objectives::{Objective};

pub struct TwoTreePavingOptimalSplit<'a> {
    pub config: &'a mut Configuration,
    pub nb_trees_to_add: usize,
    pub precision: usize,
    pub evaluator: ScoreEvaluator,
}

impl<'a> TwoTreePavingOptimalSplit<'a> {
    pub fn new(
        config: &'a mut Configuration,
        nb_trees_to_add: usize,
        precision: usize,
        evaluator: ScoreEvaluator,
    ) -> Self {
        Self {
            config,
            nb_trees_to_add,
            precision,
            evaluator,
        }
    }

    fn _evaluate(&mut self, tree_angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        let config = Paving::
            create_initial_pattern_config(tree, dy, self.precision);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new( self.nb_trees_to_add, self.precision);
        
        let nb_patterns = self.nb_trees_to_add / 2;
        
        paving.pave_optimal_split(nb_patterns, &config, self.config);

        // 4. Get the score
        let score = self.evaluator.evaluate(self.config);

        println!("score : {}", score);

        score
    }
}

impl Objective<(f64, f64)> for TwoTreePavingOptimalSplit<'_> {
    
    fn evaluate(&mut self, params: (f64, f64)) -> f64 {
        self._evaluate(params.0, params.1)
    }
}


pub struct OneTreePavingOptimalSplit<'a> {
    pub config: &'a mut Configuration,
    pub nb_trees_to_add: usize,
    pub precision: usize,
    pub evaluator: ScoreEvaluator,
}

impl<'a> OneTreePavingOptimalSplit<'a> {
    pub fn new(
        config: &'a mut Configuration,
        nb_trees_to_add: usize,
        precision: usize,
        evaluator: ScoreEvaluator,
    ) -> Self {
        Self {
            config,
            nb_trees_to_add,
            precision,
            evaluator,
        }
    }

    fn _evaluate(&mut self, tree_angle: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let config = Configuration
            ::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        // 3. Create Paving and solve
        let mut paving = Paving::
            new( self.nb_trees_to_add, self.precision);
        
        let nb_patterns = self.nb_trees_to_add;
        
        paving.pave_optimal_split(nb_patterns, &config, self.config);

        // 4. Get the score
        let score = self.evaluator.evaluate(self.config);

        println!("score : {}", score);

        score
    }
}

impl Objective<f64> for OneTreePavingOptimalSplit<'_> {
    
    fn evaluate(&mut self, param: f64) -> f64 {
        self._evaluate(param)
    }
}
