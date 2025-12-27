use crate::prelude::{Configuration};



pub trait Initializer {
    fn initialize(n : usize) -> Configuration;
}

mod random_init;

pub use random_init::RandomInitializer;

mod tiled_init;
pub use tiled_init::TiledInitializer;
