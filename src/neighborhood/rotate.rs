use super::Neighborhood;
use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct Rotate {
    pub max_angle_change: f64,
    max_iterations: usize,
}

impl Rotate {
    pub fn new(max_angle_change: f64, max_iterations: usize) -> Self {
        Self {
            max_angle_change,
            max_iterations,
        }
    }
}

impl Neighborhood for Rotate {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        if config.forest.is_empty() {
            return;
        }

        let idx = rng.random_range(0..config.forest.len());
        let tree = config.forest[idx].clone();

        // Try small rotations
        for _ in 0..self.max_iterations {
            let angle_delta = rng.random_range(-self.max_angle_change..self.max_angle_change);
            let new_angle = (tree.angle + angle_delta) % 360.0;

            {
                config.update_tree(idx, tree.center_x, tree.center_y, new_angle);
            }

            let is_valid = { config.check_from(idx) };

            if is_valid {
                return;
            } else {
                // Revert
                config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
            }
        }
    }
    fn name(&self) -> String {
        format!(
            "Rotate(max_angle_change: {}, max_iterations: {})",
            self.max_angle_change, self.max_iterations
        )
    }
}
