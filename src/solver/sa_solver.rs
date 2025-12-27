use rand::rngs::StdRng;
use rand::SeedableRng;

use rayon::prelude::*;
use indicatif::{ProgressBar, ParallelProgressIterator};

use crate::prelude::Configuration;
use crate::init::Initializer;
use crate::heuristics::{SimulatedAnnealing, Heuristic};
use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;

use super::Solver;


pub struct SimulatedAnnealingSolver;


impl < E: Evaluator + Send + Sync, N: Neighborhood + Send + Sync, I: Initializer > Solver<E, N, I> for SimulatedAnnealingSolver {
    fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration> {
        println!("Starting Simulated Annealing Solver...");
        let iterations = (1..200).collect::<Vec<_>>();
        let pb = ProgressBar::new(iterations.len() as u64);
        
        let solutions: Vec<Configuration> = iterations
            .par_iter()
            .progress_with(pb)
            .map(|&n| {
                let config = I::initialize(n as usize);
                let mut heuristic = SimulatedAnnealing::new(
                    1000.0,          // initial_temperature
                    0.999,           // cooling_rate
                    1.0,             // stopping_temperature
                    0.9,             // acceptance_smoothing_factor
                    0.8,             // initial_acceptance_rate
                    0.9,             // delta_fitness_smoothing_factor
                    eval,
                    neighborhood,
                    StdRng::from_os_rng(), // Different seed per iteration
                );
                heuristic.run(config)
            })
            .collect();

        solutions
    }
}