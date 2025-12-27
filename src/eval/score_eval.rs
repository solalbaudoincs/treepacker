use crate::prelude::{Configuration};
use super::Evaluator;

#[derive(Clone, Copy)]
pub struct ScoreEvaluator;


impl Evaluator for ScoreEvaluator {
    fn evaluate(&self, config: &Configuration) -> f64 {
        config.score()
    }
}