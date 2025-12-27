use  crate::prelude::{Configuration};
use rand::rngs::StdRng;


pub trait Neighborhood : Copy + Clone {
    // A neighborhood takes a configuration and returns an iterable of neighboring configurations
    fn get_neighbor(&self, config: &Configuration, rng: &mut StdRng) -> Configuration;
}

mod move_random_tree;
pub use move_random_tree::MoveRandomTree;
