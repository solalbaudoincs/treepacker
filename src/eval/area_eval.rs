use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct AreaEvaluator;

impl Evaluator for AreaEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        let (width, height) = config.bounding_box_dimensions();
        let area = width * height;
        println!("AreaEvaluator: width = {}, height = {}, area = {}\n", width, height, area);
        area
    }
}
