use crate::prelude::TreeWrapper;

#[derive(Clone)]
pub enum LiveMessage {
    BestConfig(Vec<TreeWrapper>),
    CurrentConfig(Vec<TreeWrapper>),
    // (iteration, score)
    UpdateScore(f64, f64),
    Log(String),
}
