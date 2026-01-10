use crate::prelude::Configuration;

#[derive(Clone)]
pub enum LiveMessage {
    BestConfig(Configuration),
    CurrentConfig(Configuration),
    // (iteration, score)
    UpdateScore(f64, f64),
    Log(String),
}
