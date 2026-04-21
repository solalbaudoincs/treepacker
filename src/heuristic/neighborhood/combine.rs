use super::{Neighborhood, NeighborhoodRegistry};
use crate::log_info;
use crate::prelude::Configuration;
use rand::Rng;

#[derive(Clone)]
pub struct RandomNeighborhood {
    neighborhoods: Vec<NeighborhoodRegistry>,
    probabilities: Vec<f64>,
}

impl RandomNeighborhood {
    pub fn new(params: Vec<(NeighborhoodRegistry, f64)>) -> Self {
        let probabilities: Vec<f64> = params.iter().map(|&(_, p)| p).collect();
        let prob_sum: f64 = probabilities.iter().sum();
        let normalized_probs: Vec<f64> = probabilities.iter().map(|&p| p / prob_sum).collect();
        let neighborhoods: Vec<NeighborhoodRegistry> = params.into_iter().map(|(n, _)| n).collect();
        RandomNeighborhood {
            neighborhoods,
            probabilities: normalized_probs,
        }
    }
}

impl Neighborhood for RandomNeighborhood {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut rand::rngs::StdRng) {
        let choice: f64 = rng.random_range(0.0..1.0);
        let mut cumulative_prob = 0.0;
        for (i, &prob) in self.probabilities.iter().enumerate() {
            cumulative_prob += prob;
            if choice <= cumulative_prob {
                (self.neighborhoods[i]).get_neighbor(config, rng);
                return;
            }
        }
        log_info!("WARNING: Probabilities do not sum to 1.0, defaulting to random neighborhood.");
        let idx = rng.random_range(0..(self.neighborhoods.len()));
        (self.neighborhoods[idx]).get_neighbor(config, rng) //
    }
    fn name(&self) -> String {
        format!(
            "RandomNeighborhood({})",
            self.neighborhoods
                .iter()
                .map(|n| n.name())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}
