use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct LineEvaluator;

impl Evaluator for LineEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        let (width, _) = config.bounding_box_dimensions();
        width
    }
}
