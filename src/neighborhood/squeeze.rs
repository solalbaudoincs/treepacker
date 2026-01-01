use super::Neighborhood;
use crate::prelude::Configuration;

use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct AffineSqueeze {
    pub step: f64,
}

impl Neighborhood for AffineSqueeze {
    fn get_neighbor(&mut self, config: &Configuration, _rng: &mut StdRng) -> Configuration {
        //affine transform that squeezes the configuration towards the center
        let mut new_config = {
            profile!("Squeeze::clone_forest");
            config.clone()
        };

        
        // Limit iterations to prevent freezing if step is very small
        for _ in 0..1000 {
            for id in 0..new_config.forest.len() {
                let (min_x, min_y, max_x, max_y) = new_config.bounding_box();
                let center_x = (min_x + max_x) / 2.0;
                let center_y = (min_y + max_y) / 2.0;
                let (old_x, old_y, old_angle) = {
                    let tree = &new_config.forest[id];
                    (tree.center_x, tree.center_y, tree.angle)
                };

                let new_x = old_x + (center_x - old_x) * self.step;
                let new_y = old_y + (center_y - old_y) * self.step;

                new_config.update_tree(id, new_x, new_y, old_angle);

                if !new_config.check_from(id) {
                    // Revert this tree and return the last valid state
                    new_config.update_tree(id, old_x, old_y, old_angle);
                    return new_config;
                }
            }
        }
        new_config
    }
    fn name(&self) -> String {
        String::from("AffineSqueeze")
    }
}
