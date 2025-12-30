use super::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct ScoreEvaluator;

impl Evaluator for ScoreEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        config.score()
    }
}
