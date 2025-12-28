use crate::prelude::Configuration;
use rand::rngs::StdRng;
use rand::Rng;
use super::Neighborhood;

#[derive(Copy, Clone)]
pub struct SwapTrees;

impl Neighborhood for SwapTrees {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = config.clone();
        let n = new_config.forest.len();
        if n < 2 {
            return new_config;
        }

        // Try to swap two trees
        for _ in 0..10 {
            let i = rng.random_range(0..n);
            let j = rng.random_range(0..n);
            if i == j { continue; }

            let t1 = new_config.forest[i].clone();
            let t2 = new_config.forest[j].clone();

            // Swap positions, keep angles
            new_config.update_tree(i, t2.center_x, t2.center_y, t1.angle);
            new_config.update_tree(j, t1.center_x, t1.center_y, t2.angle);

            if new_config.check() {
                return new_config;
            } else {
                // Revert
                new_config.update_tree(i, t1.center_x, t1.center_y, t1.angle);
                new_config.update_tree(j, t2.center_x, t2.center_y, t2.angle);
            }
        }
        
        new_config
    }
    fn name(&self) -> String {
        String::from("SwapTrees")
    }
}
