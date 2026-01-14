use super::Neighborhood;
use crate::prelude::Configuration;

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
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {

        let n = config.forest.len();
        if n < 2 {
            return;
        }

        // Try to swap two trees
        for _ in 0..self.max_iterations {
            let i = rng.random_range(0..n);
            let j = rng.random_range(0..n);
            if i == j {
                continue;
            }

            let t1 = config.forest[i].clone();
            let t2 = config.forest[j].clone();

            // Swap positions, keep angles
            // Swap positions, keep angles
            {
                config.update_tree(i, t2.center_x, t2.center_y, t1.angle);

                config.update_tree(j, t1.center_x, t1.center_y, t2.angle);
            }

            let is_invalid = config.has_collision_with(i) || config.has_collision_with(j);

            if !is_invalid {
                // Accept the new composition
                break;
            } else {
                // Revert
                config.update_tree(i, t1.center_x, t1.center_y, t1.angle);
                config.update_tree(j, t2.center_x, t2.center_y, t2.angle);
            }
        }
    }
    fn name(&self) -> String {
        String::from("SwapTrees")
    }
}
