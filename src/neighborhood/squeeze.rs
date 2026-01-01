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
        let mut new_forest = {
            profile!("Squeeze::clone_forest");
            config.forest.clone()
        };

        let (min_x, min_y, max_x, max_y) = config.bounding_box();
        let center_x = (min_x + max_x) / 2.0;
        let center_y = (min_y + max_y) / 2.0;
        {
            profile!("Squeeze::update");
            for tree in new_forest.iter_mut() {
                tree.center_x += (center_x - tree.center_x) * self.step;
                tree.center_y += (center_y - tree.center_y) * self.step;
            }
        }
        let new_config = Configuration::new(new_forest, config.n);
        if new_config.check() {
            new_config
        } else {
            config.clone()
        }
    }
    fn name(&self) -> String {
        String::from("AffineSqueeze")
    }
}
