use super::Neighborhood;
use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct Slide {
    max_iterations: usize,
    max_slide: f64,
}

impl Slide {
    pub fn new(max_iterations: usize, max_slide: f64) -> Self {
        Self {
            max_iterations,
            max_slide,
        }
    }
}

impl Neighborhood for Slide {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        if config.forest.is_empty() {
            return;
        }

        let idx = rng.random_range(0..config.forest.len());
        let tree = config.forest[idx].clone();

        // Try sliding
        for _ in 0..self.max_iterations {
            let is_x = rng.random_bool(0.5);
            let delta = rng.random_range(-self.max_slide..self.max_slide);

            let new_x = if is_x {
                tree.center_x + delta
            } else {
                tree.center_x
            };
            let new_y = if !is_x {
                tree.center_y + delta
            } else {
                tree.center_y
            };

            {
                config.update_tree(idx, new_x, new_y, tree.angle);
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
            "Slide(max_iterations: {}, max_slide: {})",
            self.max_iterations, self.max_slide
        )
    }
}
