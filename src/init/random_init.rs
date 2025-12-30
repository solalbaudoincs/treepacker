use super::Initializer;
use crate::prelude::{ChristmasTree, Configuration};

use rand::Rng;

pub struct RandomInitializer;

impl Initializer for RandomInitializer {
    fn initialize(nb_trees: usize) -> Configuration {
        let mut rng = rand::rng();
        let mut forest = Vec::with_capacity(nb_trees);

        // 1. Initial placement: Random in a reasonably sized box
        let side = 1.1 * (nb_trees as f64).sqrt();
        for _ in 0..nb_trees {
            let x = rng.random_range(0.0..side);
            let y = rng.random_range(0.0..side);
            let angle = rng.random_range(0.0..360.0);
            forest.push(ChristmasTree::new(x, y, angle));
        }
        let mut config = Configuration::new(forest);
        // Solve collisions
        while !config.check() {
            for collision in config.collisions().collect::<Vec<_>>() {
                // Simple resolution: move one of the trees randomly
                let new_x = rng.random_range(0.0..side);
                let new_y = rng.random_range(0.0..side);
                let new_angle = rng.random_range(0.0..360.0);
                config.update_tree(collision.0, new_x, new_y, new_angle);
            }
        }
        config
    }
}
