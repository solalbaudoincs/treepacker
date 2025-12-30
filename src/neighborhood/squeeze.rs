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

        while { config.check() } && iterations < self.max_iterations {
            // keep old config to revert if we dont accept
            self.old_config_buffer.clone_from(config);
            let (width, height) = config.bounding_box_dimensions();
            let center_x = width / 2.0;
            let center_y = height / 2.0;
            {
                for tree in config.forest.iter_mut() {
                    tree.center_x += (center_x - tree.center_x) * self.step;
                    tree.center_y += (center_y - tree.center_y) * self.step;
                }
            }
            iterations += 1;
        }

        if !{ config.check() } {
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
