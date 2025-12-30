use super::Neighborhood;
use crate::prelude::Configuration;
use coarse_prof::profile;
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
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = {
            profile!("Slide::clone");
            config.clone()
        };
        if new_config.forest.is_empty() {
            return new_config;
        }

        let idx = rng.random_range(0..new_config.forest.len());
        let tree = new_config.forest[idx].clone();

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
                profile!("Slide::update_tree");
                new_config.update_tree(idx, new_x, new_y, tree.angle);
            }

            let is_valid = {
                profile!("Slide::check");
                new_config.check_from(idx)
            };
            if is_valid {
                return new_config;
            } else {
                // Revert
                {
                    profile!("Slide::revert");
                    new_config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
                }
            }
        }

        new_config
    }
    fn name(&self) -> String {
        format!(
            "Slide(max_iterations: {}, max_slide: {})",
            self.max_iterations, self.max_slide
        )
    }
}
