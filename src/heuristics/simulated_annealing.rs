use super::Heuristic;

use crate::prelude::{Configuration};
use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;

use rand::rngs::StdRng;
use rand::Rng;


#[derive(Clone)]
pub struct SimulatedAnnealing <E : Evaluator, N : Neighborhood> {
    pub initial_temperature: f64,
    pub cooling_rate: f64,
    pub stopping_temperature: f64,
    pub temperature: f64,

    pub eval : E,
    pub neighborhood : N, 
    pub rng: StdRng,

    // Average acceptance rate of worse solutions
    pub avg_acceptance_rate: Option<f64>,
    pub acceptance_smoothing_factor: f64,

    // Desired initial acceptance rate
    pub initial_acceptance_rate: f64,
    pub has_attained_initial_rate: bool,

    // Average change in fitness when accepting a worse solution
    pub avg_delta_fitness: Option<f64>,
    pub delta_fitness_smoothing_factor: f64,

    // Avg fitness of the current solutions
    pub current_fitness_avg: Option<f64>,

    pub iteration: usize,

    // Early stopping
    pub max_steps_without_improvement: usize,
    pub min_improvement_ratio: f64,
    pub steps_without_improvement: usize,
    pub best_config: Option<Configuration>,
    pub best_fitness: f64,
}

impl<E: Evaluator, N: Neighborhood> SimulatedAnnealing<E, N> {
    pub fn new(
        initial_temperature: f64,
        cooling_rate: f64,
        stopping_temperature: f64,
        acceptance_smoothing_factor: f64,
        initial_acceptance_rate: f64,
        delta_fitness_smoothing_factor: f64,
        max_steps_without_improvement: usize,
        min_improvement_ratio: f64,
        eval: E,
        neighborhood: N,
        rng: StdRng,
    ) -> Self {
        SimulatedAnnealing {
            initial_temperature,
            cooling_rate,
            stopping_temperature,
            temperature: initial_temperature,
            eval,
            neighborhood,
            rng,
            avg_acceptance_rate: None,
            acceptance_smoothing_factor,
            initial_acceptance_rate,
            has_attained_initial_rate: false,
            avg_delta_fitness: None,
            delta_fitness_smoothing_factor,
            current_fitness_avg: None,
            iteration: 0,
            max_steps_without_improvement,
            min_improvement_ratio,
            steps_without_improvement: 0,
            best_config: None,
            best_fitness: f64::INFINITY,
        }
    }

    pub fn update_avg_acceptance_rate(
        accepted: bool, probability: f64, avg_acceptance_rate: &mut Option<f64>, acceptance_smoothing_factor: f64
    ) {
        let current_rate = if accepted { 1.0 } else { probability };

        let avg = avg_acceptance_rate.get_or_insert(current_rate);
        *avg = acceptance_smoothing_factor * (*avg)
            + (1.0 - acceptance_smoothing_factor) * current_rate;
    }

    pub fn update_temperature(&mut self, current_score: f64, neighbor_score: f64) {
        let delta = (neighbor_score - current_score).abs();
        
        // Update average delta fitness
        let avg = self.avg_delta_fitness.get_or_insert(delta);
        *avg = self.delta_fitness_smoothing_factor * (*avg) + (1.0 - self.delta_fitness_smoothing_factor) * delta;

        // Update temperature based on average delta fitness and average acceptance probability
        if let (Some(avg_delta), Some(avg_rate)) =
            (self.avg_delta_fitness, self.avg_acceptance_rate)
            && avg_rate > 0.0 && avg_rate < 1.0 {
                let new_temp = -avg_delta / avg_rate.ln();
                self.temperature = new_temp.max(self.temperature);
            }
    }

    pub fn start_condition_met(&mut self) -> bool {
        if self.has_attained_initial_rate {
            return true;
        }

        if self.avg_acceptance_rate.unwrap_or(0.0) > self.initial_acceptance_rate {
            self.has_attained_initial_rate = true;
            return true;
        }

        false
    }

    pub fn acceptance_probability(
        current_score: f64,
        neighbor_score: f64,
        temperature: f64,
    ) -> f64 {
        if neighbor_score < current_score {
            1.0
        } else {
            ((current_score - neighbor_score) / temperature).exp()
        }
    }

    pub fn single_step(&mut self, mut config: Configuration) -> Configuration {
        let neighbor = self.neighborhood.get_neighbor(&config, &mut self.rng);
        let current_score = self.eval.evaluate(&config);
        let neighbor_score = self.eval.evaluate(&neighbor);

        let accept_prob = Self::acceptance_probability(current_score, neighbor_score, self.temperature);
        
        Self::update_avg_acceptance_rate(
            neighbor_score < current_score, 
            accept_prob, 
            &mut self.avg_acceptance_rate, 
            self.acceptance_smoothing_factor
        );
        
        let u: f64 = self.rng.random_range(0.0..1.0);

        if u < accept_prob {
            config = neighbor;
            let current_avg_fitness = self.current_fitness_avg.get_or_insert(neighbor_score);
            *current_avg_fitness = 0.9 * (*current_avg_fitness) + 0.1 * neighbor_score;

            if neighbor_score < self.best_fitness {
                if neighbor_score < self.best_fitness * (1.0 - self.min_improvement_ratio) {
                    self.steps_without_improvement = 0;
                    self.best_config = Some(config.clone());
                } else {
                    self.steps_without_improvement += 1;
                }
                self.best_fitness = neighbor_score;
            } else {
                self.steps_without_improvement += 1;
            }
        } else {
            self.steps_without_improvement += 1;
        }

        // Update temperature, either by cooling or by updating the temperature until the initial acceptance rate is reached
        if self.start_condition_met() {
            self.temperature *= self.cooling_rate;
            self.iteration += 1;
        } else {
            self.steps_without_improvement = 0;
            self.update_temperature(current_score, neighbor_score);
        }
        config
    }

    pub fn stop_condition_met(&self) -> bool {
        self.temperature < self.stopping_temperature || self.steps_without_improvement >= self.max_steps_without_improvement
    }

    pub fn reset(&mut self) {
        self.temperature = self.initial_temperature;
        self.avg_acceptance_rate = None;
        self.has_attained_initial_rate = false;
        self.avg_delta_fitness = None;
        self.current_fitness_avg = None;
        self.iteration = 0;
        self.steps_without_improvement = 0;
        self.best_fitness = f64::INFINITY;
    }
}

impl<E: Evaluator, N: Neighborhood> Heuristic for SimulatedAnnealing<E, N> {
    fn run(&mut self, config : Configuration) -> Configuration {
        let mut conf_copy = config.clone();
        self.best_fitness = self.eval.evaluate(&conf_copy);
        self.steps_without_improvement = 0;
        while !self.stop_condition_met()  {
            conf_copy = self.single_step(conf_copy);
        }
        self.best_config.clone().unwrap_or(conf_copy)
    }
}

