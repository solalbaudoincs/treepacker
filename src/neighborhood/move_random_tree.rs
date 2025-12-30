use crate::prelude::Configuration;
use coarse_prof::profile;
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
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = {
            profile!("MoveRandomTree::clone");
            config.clone()
        };
        let tree_count = new_config.forest.len();
        if tree_count == 0 {
            return new_config;
        }

        let side = new_config.square_bounding_box_area().sqrt();

        for _ in 0..self.max_iterations {
            let tree_idx = rng.random_range(0..tree_count);
            let old_x = new_config.forest[tree_idx].center_x;
            let old_y = new_config.forest[tree_idx].center_y;
            let old_angle = new_config.forest[tree_idx].angle;

            let dx = rng.random_range(-side * self.max_translation..side * self.max_translation);
            let dy = rng.random_range(-side * self.max_translation..side * self.max_translation);
            let d_angle = rng.random_range(-self.max_rotation..self.max_rotation);

            let new_x = (old_x + dx).clamp(0.0, side);
            let new_y = (old_y + dy).clamp(0.0, side);
            let new_angle = (old_angle + d_angle) % 360.0;

            {
                profile!("MoveRandomTree::update_tree");
                new_config.update_tree(tree_idx, new_x, new_y, new_angle);
            }

            let is_valid = {
                profile!("MoveRandomTree::check");
                new_config.check_from(tree_idx)
            };

            if is_valid {
                break;
            } else {
                // Revert
                {
                    profile!("MoveRandomTree::revert");
                    new_config.update_tree(tree_idx, old_x, old_y, old_angle);
                }
            }
        }
        new_config
    }
    fn name(&self) -> String {
        format!(
            "MoveRandomTree(max_iterations: {}, max_translation: {}, max_rotation: {})",
            self.max_iterations, self.max_translation, self.max_rotation
        )
    }
}
