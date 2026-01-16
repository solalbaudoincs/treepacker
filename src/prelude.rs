pub use crate::collision_motor::*;
pub use crate::submission_io::submission::*;

use std::sync::{Mutex, OnceLock};


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternSize {
    Size1,
    Size2,
}

pub const DY_RANGE: (f64, f64) = (-1.4, 1.4);
pub const ANGLE_RANGE: (f64, f64) = (-180.0, 180.0);


#[derive(Clone)]
pub enum LiveMessage {
    BestConfig(Vec<TreeWrapper>),
    CurrentConfig(Vec<TreeWrapper>),
    // (iteration, score)
    UpdateScore(f64, f64),
    Log(String),
}

pub struct WorkSpace {
    pub config_buffer: Configuration,
    pub temp_buffer: Configuration,
    pub tree_buffer: Vec<ChristmasTree>,
}

impl WorkSpace {
    pub fn new(nb_trees: usize) -> Self {
        Self {
            config_buffer: Configuration::pre_allocate(nb_trees),
            temp_buffer: Configuration::pre_allocate(nb_trees),
            tree_buffer: Vec::with_capacity(nb_trees),
        }
    }
}

static WORKSPACE: OnceLock<Mutex<WorkSpace>> = OnceLock::new();

pub fn get_workspace(nb_trees: usize) -> &'static Mutex<WorkSpace> {
    WORKSPACE.get_or_init(|| {
        Mutex::new(WorkSpace::new(nb_trees))
    })
}
