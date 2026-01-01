use crate::eval::{AreaEvaluator, Evaluator};
use crate::prelude::{ChristmasTree, Configuration};
use crate::solver::paving::PavingSolver;
use ndarray::{Array2, ArrayView2};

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

    pub fn score(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));

        for (i, row) in x.outer_iter().enumerate() {
            let angle = row[0];
            let dy = row[1];
            
            let score = self.evaluate(angle, dy);
            results[[i, 0]] = score;
        }
        
        results
    }

    fn evaluate(&self, angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, dy, angle);
        
        let config = PavingSolver::<AreaEvaluator>::
            create_initial_two_trees_config(tree1, self.precision);

        // 3. Create PavingSolver and solve
        let mut solver = PavingSolver::
            new(config, self.nb_trees, self.evaluator.clone(), self.precision);
        
        solver.pave_line();
        
        // 4. Get the score
        let mut best_config = Configuration::new(solver.pool.line_buffer.clone());

        let score = self.evaluator.evaluate(&mut best_config);

        if score.is_finite() {
            score
        } else {
            1000.0
        }
    }
}


#[derive(Clone)]
pub struct TwoTreeAreaObjective {
    pub nb_trees: usize,
    pub precision: usize,
pub evaluator: AreaEvaluator,

}

impl TwoTreeAreaObjective {
    pub fn new(nb_trees: usize, precision: usize, evaluator: AreaEvaluator) -> Self {
        Self {
            nb_trees,
            precision,
            evaluator,
        }
    }

    pub fn score(&self, x: &ArrayView2<f64>) -> Array2<f64> {
        let mut results = Array2::zeros((x.nrows(), 1));

        for (i, row) in x.outer_iter().enumerate() {
            let angle = row[0];
            let dy = row[1];
            
            let score = self.evaluate(angle, dy);
            results[[i, 0]] = score;
        }
        
        results
    }

    fn evaluate(&self, angle: f64, dy: f64) -> f64 {
        // 1. Create the two trees configuration
        
        let tree1 = ChristmasTree::new(0.0, dy, angle);
        
        let config = PavingSolver::<AreaEvaluator>::
            create_initial_two_trees_config(tree1, self.precision);

        // 3. Create PavingSolver and solve
        let mut solver = PavingSolver::
            new(config, self.nb_trees, self.evaluator.clone(), self.precision);
        
        solver.pave_rectangle();
        
        // 4. Get the score
        let mut best_config = solver.pool.config_buffer;

        let score = self.evaluator.evaluate(&mut best_config);

        if score.is_finite() {
            print!("{}", score);
            score
        } else {
            1000.0
        }
    }
}