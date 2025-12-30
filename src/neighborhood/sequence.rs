use super::{Neighborhood, NeighborhoodRegistry};
use crate::prelude::Configuration;

#[derive(Clone)]
pub struct SequenceNeighborhood {
    neighborhoods: Vec<NeighborhoodRegistry>,
    idx: usize,
}

impl SequenceNeighborhood {
    pub fn new(neighborhoods: Vec<NeighborhoodRegistry>) -> Self {
        SequenceNeighborhood {
            neighborhoods,
            idx: 0,
        }
    }
}

impl Neighborhood for SequenceNeighborhood {
    fn get_neighbor(
        &mut self,
        config: &Configuration,
        rng: &mut rand::rngs::StdRng,
    ) -> Configuration {
        let idx = self.idx % self.neighborhoods.len();
        self.idx += 1;
        (self.neighborhoods[idx]).get_neighbor(config, rng)
    }
    fn name(&self) -> String {
        format!(
            "SequenceNeighborhood({})",
            self.neighborhoods
                .iter()
                .map(|n| n.name())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}
