use super::Neighborhood;
use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct SlideRandomTree {
    max_iterations: usize,
    max_slide: f64,
    move_x_probability: f64,
}

impl SlideRandomTree {
    pub fn new(max_iterations: usize, max_slide: f64, move_x_probability: f64) -> Self {
        Self {
            max_iterations,
            max_slide,
            move_x_probability,
        }
    }
}

impl Neighborhood for SlideRandomTree {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        if config.forest.is_empty() {
            return;
        }

        for _ in 0..self.max_iterations {
            let idx = rng.random_range(0..config.forest.len());
            let tree = config.forest[idx].clone();

            let move_x = rng.random_bool(self.move_x_probability);
            let delta = rng.random_range(-self.max_slide..self.max_slide);

            let mut new_x = tree.center_x;
            let mut new_y = tree.center_y;

            if move_x {
                new_x = tree.center_x + delta;
            } else {
                new_y = tree.center_y + delta;
            }

            config.update_tree(idx, new_x, new_y, tree.angle);

            let is_valid = config.check_from(idx);
            config.is_valid = Some(is_valid);

            if is_valid {
                // Accept the new composition
                break;
            } else {
                // Revert
                config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
                config.is_valid = Some(true);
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
