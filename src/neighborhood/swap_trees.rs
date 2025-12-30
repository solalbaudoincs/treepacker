use super::Neighborhood;
use crate::prelude::Configuration;
use coarse_prof::profile;
use rand::Rng;
use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct SwapTrees {
    max_iterations: usize,
}

impl SwapTrees {
    pub fn new(max_iterations: usize) -> Self {
        Self { max_iterations }
    }
}

impl Neighborhood for SwapTrees {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = {
            profile!("SwapTrees::clone");
            config.clone()
        };
        let n = new_config.forest.len();
        if n < 2 {
            return new_config;
        }

        // Try to swap two trees
        for _ in 0..self.max_iterations {
            let i = rng.random_range(0..n);
            let j = rng.random_range(0..n);
            if i == j {
                continue;
            }

            let t1 = new_config.forest[i].clone();
            let t2 = new_config.forest[j].clone();

            // Swap positions, keep angles
            // Swap positions, keep angles
            {
                profile!("SwapTrees::update_tree");
                new_config.update_tree(i, t2.center_x, t2.center_y, t1.angle);
                new_config.update_tree(j, t1.center_x, t1.center_y, t2.angle);
            }

            let is_valid = {
                profile!("SwapTrees::check");
                new_config.check_from(i) && new_config.check_from(j)
            };

            if is_valid {
                return new_config;
            } else {
                // Revert
                {
                    profile!("SwapTrees::revert");
                    new_config.update_tree(i, t1.center_x, t1.center_y, t1.angle);
                    new_config.update_tree(j, t2.center_x, t2.center_y, t2.angle);
                }
            }
        }

        new_config
    }
    fn name(&self) -> String {
        String::from("SwapTrees")
    }
}
