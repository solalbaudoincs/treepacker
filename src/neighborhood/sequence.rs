use super::{Neighborhood,NeighborhoodRegistry};


#[derive(Clone)]
pub struct SequenceNeighborhood {
    neighborhoods : Vec<NeighborhoodRegistry>,
    idx: usize
}



impl SequenceNeighborhood {
    pub fn new(neighborhoods: Vec<NeighborhoodRegistry>) -> Self {
        SequenceNeighborhood {
            neighborhoods,
            idx: 0
        }
    }
}

impl Neighborhood for SequenceNeighborhood {
    fn get_neighbor(&mut self, config: &crate::prelude::Configuration, rng: &mut rand::rngs::StdRng) -> crate::prelude::Configuration {
        let idx = self.idx % self.neighborhoods.len();
        self.idx += 1;
        (self.neighborhoods[idx]).get_neighbor(config, rng)         //
    }
    fn name(&self) -> String {
        String::from("SequenceNeighborhood")
    }
}