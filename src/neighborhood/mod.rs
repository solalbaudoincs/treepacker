use crate::prelude::Configuration;
use coarse_prof::profile;
use rand::rngs::StdRng;

pub trait Neighborhood: Clone {
    // A neighborhood takes a configuration and returns an iterable of neighboring configurations
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration;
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
pub use rotate::Rotate;
mod slide;
pub use slide::Slide;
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
    BanditNeighborhood(BanditNeighborhood),
    Gravitate(Gravitate),
    Physics(Physics),
    SwapTrees(SwapTrees),
    Rotate(Rotate),
    Slide(Slide),
    Squeeze(AffineSqueeze),
}

impl Neighborhood for NeighborhoodRegistry {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        match self {
            NeighborhoodRegistry::MoveRandomTree(n) => {
                profile!("MoveRandomTree");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::CombineNeighborhood(n) => {
                profile!("CombineNeighborhood");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::BanditNeighborhood(n) => {
                profile!("BanditNeighborhood");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::Gravitate(n) => {
                profile!("Gravitate");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::Physics(n) => {
                profile!("Physics");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::SwapTrees(n) => {
                profile!("SwapTrees");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::Rotate(n) => {
                profile!("Rotate");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::Slide(n) => {
                profile!("Slide");
                n.get_neighbor(config, rng)
            }
            NeighborhoodRegistry::Squeeze(n) => {
                profile!("Squeeze");
                n.get_neighbor(config, rng)
            }
        }
    }
    fn name(&self) -> String {
        match self {
            NeighborhoodRegistry::MoveRandomTree(n) => n.name(),
            NeighborhoodRegistry::CombineNeighborhood(n) => n.name(),
            NeighborhoodRegistry::BanditNeighborhood(n) => n.name(),
            NeighborhoodRegistry::Gravitate(n) => n.name(),
            NeighborhoodRegistry::Physics(n) => n.name(),
            NeighborhoodRegistry::SwapTrees(n) => n.name(),
            NeighborhoodRegistry::Rotate(n) => n.name(),
            NeighborhoodRegistry::Slide(n) => n.name(),
            NeighborhoodRegistry::Squeeze(n) => n.name(),
        }
    }
}
