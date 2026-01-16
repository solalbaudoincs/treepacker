use super::Initializer;
use crate::optimizer::optimizers::Optimizer;
use crate::optimizer::objectives::Objective;
use crate::prelude::*;
use crate::eval::Evaluator;

pub struct ExactInit<O> {
    optimizer: O,
    ranges: Vec<(f64, f64)> // ((min_x, min_y, min_angle), (max_x, max_y, max_angle))
}

impl<O: Optimizer<f64>> Initializer for ExactInit<O> {
    fn initialize<E: Evaluator, Obj: Objective<Vec<f64>>>(&mut self, nb_trees: usize, objective: &Obj, config: &mut Configuration) -> () {        
        let (best_params, _) = self.optimizer.optimize::<E, Obj>(&self.ranges[..], objective);

        for i in 0..nb_trees {
            let x = best_params[i * 3];
            let y = best_params[i * 3 + 1];
            let angle = best_params[i * 3 + 2];
            let tree = ChristmasTree::new(x, y, angle);
            config.forest.push(tree);
        }
        config.rebuild_rtree();
    }
}