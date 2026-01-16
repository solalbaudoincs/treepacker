use crate::optimizer::{insertion::InsertionStrategy, optimizers::Optimizer, objectives::Objective};
use crate::eval::Evaluator;
use crate::prelude::*;
use crate::utils::Border;


pub struct IrregularInsertion<O> {
    pub nb_angle_samples: usize,
    pub optimizer: O,
}

impl<O: Optimizer<f64>> InsertionStrategy for IrregularInsertion<O> {
    fn insert<E: Evaluator, Obj: Objective<Vec<f64>>>(
        &mut self,
        nb_trees_to_add: usize, 
        border: Border,
        base_config: &mut Configuration, 
        objective: &Obj,
    ) {
        let (min_x, min_y, max_x, max_y) = base_config.bounding_box();
        let (config_width, config_height) = (max_x - min_x, max_y - min_y);

        // Decide ranges based on the border to exploit the strip adjacent to that border.
        let (x_low, x_high, y_low, y_high) = match border {
            Border::Left => (
                min_x - config_width / 2.0,
                min_x,
                min_y,
                max_y,
            ),
            Border::Right => (
                max_x,
                max_x + config_width / 2.0,
                min_y,
                max_y,
            ),
            Border::Top => (
                min_x,
                max_x,
                max_y,
                max_y + config_height / 2.0,
            ),
            Border::Bottom => (
                min_x,
                max_x,
                min_y - config_height / 2.0,
                min_y,
            ),
        };

        // Build flat ranges: for each tree we optimize x,y,angle
        let ranges = (0..nb_trees_to_add).flat_map(|_| {
            vec![
                (x_low, x_high), // x position
                (y_low, y_high), // y position
                (0.0, 360.0),    // angle
            ]
        }).collect::<Vec<(f64, f64)>>();

        let (best_params, _) = self.optimizer.optimize::<E, Obj>(&ranges[..], objective);

        // Insert trees using the optimized flattened parameters
        for i in 0..nb_trees_to_add {
            let x = best_params[i * 3];
            let y = best_params[i * 3 + 1];
            let angle = best_params[i * 3 + 2];
            let tree = ChristmasTree::new(x, y, angle);
            base_config.forest.push(tree);
        }

        base_config.rebuild_rtree();
    }

    fn name(&self) -> &str {
        "IrregularInsertion"
    }
}