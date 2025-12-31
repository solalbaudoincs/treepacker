use super::Heuristic;

use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;
use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

#[derive(Clone)]
pub struct SimulatedAnnealing<E: Evaluator, N: Neighborhood> {
    pub initial_temperature: f64,
    pub cooling_rate: f64,
    pub temperature: f64,

    // Hyperparameter that controls the acceptance probability and the scale of the problem in the acceptance probability function
    pub acceptance_probability_factor: f64,

    pub eval: E,
    pub neighborhood: N,
    pub rng: StdRng,

    // Average acceptance rate of worse solutions
    pub avg_acceptance_rate: Option<f64>,
    pub acceptance_smoothing_factor: f64,

    // Desired initial acceptance rate
    pub initial_acceptance_rate: f64,
    pub has_attained_initial_rate: bool,

    // Desired stopping acceptance probability
    pub stopping_probability: f64,

    // Average change in fitness when accepting a worse solution
    pub avg_delta_fitness: Option<f64>,
    pub delta_fitness_smoothing_factor: f64,

    // Avg fitness of the current solutions
    pub current_fitness_avg: Option<f64>,

    pub iteration: usize,

    // Fixed iteration count
    pub max_iterations: usize,

    pub best_config: Option<Configuration>,
    pub best_fitness: f64,

    pub current_score: Option<f64>,
}

impl<E: Evaluator, N: Neighborhood> SimulatedAnnealing<E, N> {
    pub fn new(
        initial_temperature: f64,
        acceptance_probability_factor: f64,
        acceptance_smoothing_factor: f64,
        initial_acceptance_rate: f64,
        stopping_probability: f64,
        delta_fitness_smoothing_factor: f64,
        max_iterations: usize,
        eval: E,
        neighborhood: N,
        rng: StdRng,
    ) -> Self {
        // Cooling rate will be calculated once we know the initial temperature from warming phase
        // For now, set a placeholder that will be updated
        SimulatedAnnealing {
            initial_temperature,
            cooling_rate: 1.0, // Will be calculated after warming phase
            temperature: initial_temperature,
            acceptance_probability_factor,
            max_iterations,
            eval,
            neighborhood,
            rng,
            avg_acceptance_rate: None,
            acceptance_smoothing_factor,
            initial_acceptance_rate,
            has_attained_initial_rate: false,
            stopping_probability,
            avg_delta_fitness: None,
            delta_fitness_smoothing_factor,
            current_fitness_avg: None,
            iteration: 0,
            best_config: None,
            best_fitness: f64::INFINITY,
            current_score: None,
        }
    }

    /// Calculate the cooling rate needed to reach the stopping probability in max_iterations
    pub fn calculate_cooling_rate(&self) -> f64 {
        if let Some(avg_delta) = self.avg_delta_fitness {
            // T_stop = -avg_delta / ln(stopping_probability)
            let t_stop = -avg_delta / self.stopping_probability.ln();
            // cooling_rate = (T_stop / T_initial)^(1/max_iterations)
            let ratio = t_stop / self.temperature;
            if ratio > 0.0 && ratio < 1.0 {
                ratio.powf(1.0 / self.max_iterations as f64)
            } else {
                0.99 // Fallback to a reasonable default
            }
        } else {
            0.99 // Fallback before we have delta fitness data
        }
    }

    pub fn update_avg_acceptance_rate(
        accepted: bool,
        probability: f64,
        avg_acceptance_rate: &mut Option<f64>,
        acceptance_smoothing_factor: f64,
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
        *avg = self.delta_fitness_smoothing_factor * (*avg)
            + (1.0 - self.delta_fitness_smoothing_factor) * delta;

        // Update temperature based on average delta fitness and average acceptance probability
        if let (Some(avg_delta), Some(avg_rate)) =
            (self.avg_delta_fitness, self.avg_acceptance_rate)
            && avg_rate > 0.0
            && avg_rate < 1.0
        {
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
        acceptance_probability_factor: f64,
        current_score: f64,
        neighbor_score: f64,
        temperature: f64,
    ) -> f64 {
        if neighbor_score < current_score {
            1.0
        } else {
            // Normalize acceptance probability so that it doesnt depends on scale of the problem
            // acceptance_probability_factor is a hyperparameter that controls the acceptance probability
            (acceptance_probability_factor * (current_score - neighbor_score)
                / (temperature * current_score))
                .exp()
        }
    }

    pub fn single_step(&mut self, mut config: Configuration) -> Configuration {
        let mut neighbor = config.clone();

        self.neighborhood.get_neighbor(&mut neighbor, &mut self.rng);

        let current_score = self
            .current_score
            .get_or_insert_with(|| self.eval.evaluate(&mut config));

        let neighbor_score = self.eval.evaluate(&mut neighbor);

        let accept_prob = Self::acceptance_probability(
            self.acceptance_probability_factor,
            *current_score,
            neighbor_score,
            self.temperature,
        );

        Self::update_avg_acceptance_rate(
            neighbor_score < *current_score,
            accept_prob,
            &mut self.avg_acceptance_rate,
            self.acceptance_smoothing_factor,
        );

        let u: f64 = self.rng.random_range(0.0..1.0);

        if neighbor_score < self.best_fitness {
            self.best_config = Some(config.clone());
            self.best_fitness = neighbor_score;
        }
        if u < accept_prob {
            config = neighbor;
            self.current_score = Some(neighbor_score);
            let current_avg_fitness = self.current_fitness_avg.get_or_insert(neighbor_score);
            *current_avg_fitness = 0.9 * (*current_avg_fitness) + 0.1 * neighbor_score;

            if neighbor_score < self.best_fitness {
                self.best_config = Some(neighbor.clone());
                self.best_fitness = neighbor_score;
            }
            neighbor
        } else {
            config
        };

        // Update temperature, either by cooling or by updating the temperature until the initial acceptance rate is reached
        if self.start_condition_met() {
            // On first iteration after warming, calculate the cooling rate
            if self.iteration == 0 {
                self.cooling_rate = self.calculate_cooling_rate();
            }
            self.temperature *= self.cooling_rate;
            self.iteration += 1;
        } else {
            let cur_score = *self.current_score.as_ref().unwrap();
            self.update_temperature(cur_score, neighbor_score);
        }
        next_config
    }

    pub fn stop_condition_met(&self) -> bool {
        self.iteration >= self.max_iterations
    }

    pub fn reset(&mut self) {
        self.temperature = self.initial_temperature;
        self.cooling_rate = 1.0;
        self.avg_acceptance_rate = None;
        self.has_attained_initial_rate = false;
        self.avg_delta_fitness = None;
        self.current_fitness_avg = None;
        self.iteration = 0;
        self.best_fitness = f64::INFINITY;
    }
}

impl<E: Evaluator, N: Neighborhood> Heuristic for SimulatedAnnealing<E, N> {
    fn run(&mut self, config: Configuration) -> Configuration {
        let mut conf_copy = config.clone();
        self.best_config = Some(config.clone());
        let initial_score = self.eval.evaluate(&mut conf_copy);
        self.best_fitness = initial_score;
        self.current_score = Some(initial_score);
        while !self.stop_condition_met() {
            conf_copy = self.single_step(conf_copy);
        }
        self.best_config.clone().unwrap_or(conf_copy)
    }
}
