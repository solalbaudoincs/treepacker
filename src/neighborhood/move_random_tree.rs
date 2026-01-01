use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

use super::Neighborhood;

#[derive(Copy, Clone)]
pub struct MoveRandomTree {
    max_iterations: usize,
    max_translation: f64,
    max_rotation: f64,
}

impl MoveRandomTree {
    pub fn new(max_iterations: usize, max_translation: f64, max_rotation: f64) -> Self {
        Self {
            max_iterations,
            max_translation,
            max_rotation,
        }
    }
}

impl Neighborhood for MoveRandomTree {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        let tree_count = config.forest.len();
        if tree_count == 0 {
            return;
        }

        let (width, height) = config.bounding_box_dimensions();
        let side = width.max(height);

        for _ in 0..self.max_iterations {
            if side <= f64::EPSILON {
                break;
            }
            let tree_idx = rng.random_range(0..tree_count);
            let old_x = config.forest[tree_idx].center_x;
            let old_y = config.forest[tree_idx].center_y;
            let old_angle = config.forest[tree_idx].angle;

            let dx = rng.random_range(-side * self.max_translation..side * self.max_translation);
            let dy = rng.random_range(-side * self.max_translation..side * self.max_translation);
            let d_angle = rng.random_range(-self.max_rotation..self.max_rotation);

            let new_x = (old_x + dx).clamp(0.0, side);
            let new_y = (old_y + dy).clamp(0.0, side);
            let new_angle = (old_angle + d_angle) % 360.0;

            config.update_tree(tree_idx, new_x, new_y, new_angle);

            let is_valid = config.check_from(tree_idx);

            config.is_valid = Some(is_valid);

            if is_valid {
                // Accept the new composition
                break;
            } else {
                // Revert
                config.update_tree(tree_idx, old_x, old_y, old_angle);
                config.is_valid = Some(true);
            }
        }
    }
    fn name(&self) -> String {
        format!(
            "MoveRandomTree(max_iterations: {}, max_translation: {}, max_rotation: {})",
            self.max_iterations, self.max_translation, self.max_rotation
        )
    }
}
