use  crate::prelude::{Configuration};
use rand::rngs::StdRng;


pub trait Neighborhood :  Clone {
    // A neighborhood takes a configuration and returns an iterable of neighboring configurations
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration;
}

//Basic neighborhoods
mod move_random_tree;
pub use move_random_tree::MoveRandomTree;
mod gravitate;
pub use gravitate::Gravitate;
mod physics;
pub use physics::Physics;

//Meta-neighborhoods
mod combine;
pub use combine::RandomNeighborhood;
mod sequence;
pub use sequence::SequenceNeighborhood;


#[derive(Clone)]
pub enum NeighborhoodRegistry {
    MoveRandomTree(MoveRandomTree),
    CombineNeighborhood(RandomNeighborhood),
    Gravitate(Gravitate),
    Physics(Physics),
}

impl Neighborhood for NeighborhoodRegistry {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        match self {
            NeighborhoodRegistry::MoveRandomTree(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::CombineNeighborhood(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::Gravitate(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::Physics(n) => n.get_neighbor(config, rng),
        }
    }
}