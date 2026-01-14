use super::Neighborhood;
use crate::prelude::Configuration;

use rand::rngs::StdRng;

#[derive(Clone)]
pub struct AffineSqueeze {
    pub step: f64,
    pub max_iterations: usize,
    pub old_config_buffer: Configuration,
}

impl AffineSqueeze {
    pub fn new(nb_trees: usize, step: f64, max_iterations: usize) -> Self {
        Self {
            step,
            max_iterations,
            old_config_buffer: Configuration::pre_allocate(nb_trees),
        }
    }
}

impl Neighborhood for AffineSqueeze {
    fn get_neighbor(&mut self, config: &mut Configuration, _rng: &mut StdRng) {
        //affine transform that squeezes the configuration towards the center
        let mut iterations = 0;
        self.old_config_buffer.clone_from(config);

        while !config.has_any_collision() && iterations < self.max_iterations {
            let (min_x, min_y, max_x, max_y) = config.bounding_box();
            let center_x = (min_x + max_x) / 2.0;
            let center_y = (min_y + max_y) / 2.0;

            for tree in config.forest.iter_mut() {
                tree.center_x += (center_x - tree.center_x) * self.step;
                tree.center_y += (center_y - tree.center_y) * self.step;
            }

            config.rebuild_rtree();

            iterations += 1;

            // If valid (no collision), save this state as the new best safe state
            if !config.has_any_collision() {
                self.old_config_buffer.clone_from(config);
            }
        }

        if config.has_any_collision() {
            // revert last step
            config.clone_from(&self.old_config_buffer);
        }
    }
    fn name(&self) -> String {
        format!(
            "AffineSqueeze(step: {}, max_iterations: {})",
            self.step, self.max_iterations
        )
    }
}
