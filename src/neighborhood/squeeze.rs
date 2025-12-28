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
        let mut new_config = config.clone();
        let mut iterations = 0;

        while new_config.check() && iterations < 10 {
            let (width, height) = config.bounding_box_dimensions();
            let center_x = width / 2.0;
            let center_y = height / 2.0;
            for (_index, tree) in new_config.forest.iter_mut().enumerate() {
                tree.center_x += (center_x - tree.center_x) * self.step;
                tree.center_y += (center_y - tree.center_y) * self.step;
            }
            iterations += 1;
        }

        if !config.check() {
            //revert last step
            let (width, height) = config.bounding_box_dimensions();
            let center_x = width / 2.0;
            let center_y = height / 2.0;
            for (_index, tree) in new_config.forest.iter_mut().enumerate() {
                tree.center_x -= (center_x - tree.center_x) * self.step;
                tree.center_y -= (center_y - tree.center_y) * self.step;
            }
        }
        new_config
    }
    fn name(&self) -> String {
        String::from("AffineSqueeze")
    }
}
