#[macro_use]
mod profiling;

pub mod collision_motor;


pub mod eval;
pub mod heuristics;
pub mod init;
pub mod neighborhood;
pub mod prelude;
pub mod solver;
pub mod submission_io;
pub mod objectives;
pub mod utils;
pub mod visualisation;
pub mod optimizers;
pub mod live;
#[cfg(feature = "gui")]
pub mod gui;
#[cfg(test)]
pub mod tests;
