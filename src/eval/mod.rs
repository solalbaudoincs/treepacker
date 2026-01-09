mod area_eval;
mod column_eval;
mod line_eval;
mod score_eval;

pub use column_eval::ColumnEvaluator;
pub use line_eval::LineEvaluator;
pub use score_eval::ScoreEvaluator;
pub use area_eval::AreaEvaluator;

use crate::prelude::Configuration;

pub trait Evaluator {
    fn evaluate(config: &Configuration) -> f64;
}
