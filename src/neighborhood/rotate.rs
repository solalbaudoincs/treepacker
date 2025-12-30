use super::Neighborhood;
use crate::prelude::Configuration;
use coarse_prof::profile;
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
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = {
            profile!("Rotate::clone");
            config.clone()
        };
        if new_config.forest.is_empty() {
            return new_config;
        }

        let idx = rng.random_range(0..new_config.forest.len());
        let tree = new_config.forest[idx].clone();

        // Try small rotations
        for _ in 0..self.max_iterations {
            let angle_delta = rng.random_range(-self.max_angle_change..self.max_angle_change);
            let new_angle = (tree.angle + angle_delta) % 360.0;

            {
                profile!("Rotate::update_tree");
                new_config.update_tree(idx, tree.center_x, tree.center_y, new_angle);
            }

            let is_valid = {
                profile!("Rotate::check");
                new_config.check_from(idx)
            };

            if is_valid {
                return new_config;
            } else {
                // Revert
                {
                    profile!("Rotate::revert");
                    new_config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
                }
            }
        }

        new_config
    }
    fn name(&self) -> String {
        format!(
            "Rotate(max_angle_change: {}, max_iterations: {})",
            self.max_angle_change, self.max_iterations
        )
    }
}
