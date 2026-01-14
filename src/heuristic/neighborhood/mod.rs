use crate::prelude::Configuration;

use rand::rngs::StdRng;

pub trait Neighborhood: Clone {
    // A neighborhood takes a configuration and returns an iterable of neighboring configurations
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng);
    fn get_stats(&self) -> String {
        String::new()
    }
    fn name(&self) -> String;
}

//Basic neighborhoods
mod move_random_tree;
pub use move_random_tree::MoveRandomTree;
mod gravitate;
pub use gravitate::Gravitate;
mod physics;
pub use physics::Physics;
mod swap_trees;
pub use swap_trees::SwapTrees;
mod rotate;
use rotate::RotateAllTrees;
pub use rotate::RotateSingleTree;
mod slide;
pub use slide::SlideRandomTree;
mod squeeze;
pub use squeeze::AffineSqueeze;

//Meta-neighborhoods
mod combine;
pub use combine::RandomNeighborhood;
mod sequence;
pub use sequence::SequenceNeighborhood;
mod bandit;
pub use bandit::BanditNeighborhood;

#[derive(Clone)]
pub enum NeighborhoodRegistry {
    MoveRandomTree(MoveRandomTree),
    CombineNeighborhood(RandomNeighborhood),
    Gravitate(Gravitate),
    Physics(Physics),
    SwapTrees(SwapTrees),
    RotateSingleTree(RotateSingleTree),
    RotateAllTrees(RotateAllTrees),
    SlideRandomTree(SlideRandomTree),
    Squeeze(AffineSqueeze),
}

impl Neighborhood for NeighborhoodRegistry {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        match self {
            NeighborhoodRegistry::MoveRandomTree(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::CombineNeighborhood(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::Gravitate(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::Physics(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::SwapTrees(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::RotateSingleTree(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::RotateAllTrees(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::SlideRandomTree(n) => n.get_neighbor(config, rng),
            NeighborhoodRegistry::Squeeze(n) => n.get_neighbor(config, rng),
        }
    }
    fn name(&self) -> String {
        match self {
            NeighborhoodRegistry::MoveRandomTree(n) => n.name(),
            NeighborhoodRegistry::CombineNeighborhood(n) => n.name(),
            NeighborhoodRegistry::Gravitate(n) => n.name(),
            NeighborhoodRegistry::Physics(n) => n.name(),
            NeighborhoodRegistry::SwapTrees(n) => n.name(),
            NeighborhoodRegistry::RotateSingleTree(n) => n.name(),
            NeighborhoodRegistry::RotateAllTrees(n) => n.name(),
            NeighborhoodRegistry::SlideRandomTree(n) => n.name(),
            NeighborhoodRegistry::Squeeze(n) => n.name(),
        }
    }
}
