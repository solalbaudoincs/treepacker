mod score_eval;


use crate::prelude::Configuration;

pub trait Evaluator : Copy + Clone {
    fn evaluate(&self, config: &Configuration) -> f64;
}

pub use score_eval::ScoreEvaluator;

