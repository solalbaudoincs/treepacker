use crate::prelude::{Configuration};



pub trait Initializer {
    fn initialize(&self, n: usize) -> Configuration;
}

mod random_init;

pub use random_init::RandomInitializer;

mod tiled_init;
pub use tiled_init::TiledInitializer;

mod greedy_init;
pub use greedy_init::GreedyInitializer;

mod spiral_init;
pub use spiral_init::SpiralInitializer;

mod grid_init;
pub use grid_init::GridInitializer;
