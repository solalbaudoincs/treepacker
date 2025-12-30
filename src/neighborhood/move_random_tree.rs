use crate::prelude::Configuration;
use coarse_prof::profile;
use rand::Rng;
use rand::rngs::StdRng;

use super::Neighborhood;

#[derive(Copy, Clone)]
pub struct MoveRandomTree;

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

        for _ in 0..10 {
            let tree_idx = rng.random_range(0..tree_count);
            let old_x = new_config.forest[tree_idx].center_x;
            let old_y = new_config.forest[tree_idx].center_y;
            let old_angle = new_config.forest[tree_idx].angle;

            let dx = rng.random_range(-side * 0.1..side * 0.1);
            let dy = rng.random_range(-side * 0.1..side * 0.1);
            let d_angle = rng.random_range(-10.0..10.0);

            let new_x = (old_x + dx).clamp(0.0, side);
            let new_y = (old_y + dy).clamp(0.0, side);
            let new_angle = (old_angle + d_angle) % 360.0;

            {
                profile!("MoveRandomTree::update_tree");
                new_config.update_tree(tree_idx, new_x, new_y, new_angle);
            }

            let is_valid = {
                profile!("MoveRandomTree::check");
                new_config.check()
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
        String::from("MoveRandomTree")
    }
}
