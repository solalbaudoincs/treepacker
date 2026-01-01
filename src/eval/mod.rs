mod area_eval;
mod column_eval;
mod line_eval;
mod score_eval;

pub use column_eval::ColumnEvaluator;
pub use line_eval::LineEvaluator;
pub use score_eval::ScoreEvaluator;
pub use area_eval::AreaEvaluator;

use crate::prelude::Configuration;

pub trait Evaluator: Copy + Clone {
    fn evaluate(&self, config: &mut Configuration) -> f64;
}

#[derive(Copy, Clone)]
pub enum EvaluatorRegistry {
    ColumnEvaluator(ColumnEvaluator),
    LineEvaluator(LineEvaluator),
    ScoreEvaluator(ScoreEvaluator),
    AreaEvaluator(AreaEvaluator),
}

impl Evaluator for EvaluatorRegistry {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        match self {
            EvaluatorRegistry::ColumnEvaluator(evaluator) => evaluator.evaluate(config),
            EvaluatorRegistry::LineEvaluator(evaluator) => evaluator.evaluate(config),
            EvaluatorRegistry::ScoreEvaluator(evaluator) => evaluator.evaluate(config),
            EvaluatorRegistry::AreaEvaluator(evaluator) => evaluator.evaluate(config),
        }
    }
}
