use std::marker::PhantomData;

/// A generic Simulated Annealing optimizer with adaptive cooling.
pub struct SimulatedAnnealing<P> {
    // --- Hyperparameters ---
    pub initial_temperature: f64,
    pub max_iterations: u64,

    /// Controls the acceptance probability scale.
    pub acceptance_probability_factor: f64,
    /// Smoothing factor for the average acceptance rate (0.0 to 1.0).
    pub acceptance_smoothing_factor: f64,
    /// Target initial acceptance rate (warming phase).
    pub initial_acceptance_rate: f64,
    /// Desired probability of accepting a worse solution at the end.
    pub stopping_probability: f64,
    /// Smoothing factor for the average delta fitness.
    pub delta_fitness_smoothing_factor: f64,

    // --- State ---
    pub temperature: f64,
    pub cooling_rate: f64,
    pub iteration: u64,

    pub avg_acceptance_rate: Option<f64>,
    pub avg_delta_fitness: Option<f64>,
    pub has_attained_initial_rate: bool,

    pub rng: fastrand::Rng,

    _phantom: PhantomData<P>,
}

impl<P> SimulatedAnnealing<P>
where
    P: Clone,
{
    pub fn new(
        max_iterations: u64,
        initial_temperature: f64,
        acceptance_probability_factor: f64,
        acceptance_smoothing_factor: f64,
        initial_acceptance_rate: f64,
        stopping_probability: f64,
        delta_fitness_smoothing_factor: f64,
        seed: Option<u64>,
    ) -> Self {
        let rng = if let Some(s) = seed {
            fastrand::Rng::with_seed(s)
        } else {
            fastrand::Rng::new()
        };

        Self {
            initial_temperature,
            max_iterations,
            acceptance_probability_factor,
            acceptance_smoothing_factor,
            initial_acceptance_rate,
            stopping_probability,
            delta_fitness_smoothing_factor,

            // Initial state
            temperature: initial_temperature,
            cooling_rate: 0.99, // Placeholder, calculated later
            iteration: 0,
            avg_acceptance_rate: None,
            avg_delta_fitness: None,
            has_attained_initial_rate: false,

            rng,
            _phantom: PhantomData,
        }
    }

    /// Creates a default/standard configuration for simpler usage.
    pub fn default_config(max_iterations: u64) -> Self {
        Self::new(
            max_iterations,
            100.0, // initial_temperature
            1.0,   // acceptance_probability_factor
            0.9,   // acceptance_smoothing_factor
            0.5,   // initial_acceptance_rate (target 50% acceptance at start)
            1e-4,  // stopping_probability
            0.9,   // delta_fitness_smoothing_factor
            None,  // random seed
        )
    }

    fn reset(&mut self) {
        self.temperature = self.initial_temperature;
        self.cooling_rate = 0.99;
        self.iteration = 0;
        self.avg_acceptance_rate = None;
        self.avg_delta_fitness = None;
        self.has_attained_initial_rate = false;
    }

    fn calculate_cooling_rate(&self) -> f64 {
        if let Some(avg_delta) = self.avg_delta_fitness {
            // T_stop = -avg_delta / ln(stopping_probability)
            let t_stop = -avg_delta / self.stopping_probability.ln();

            // cooling_rate = (T_stop / T_initial)^(1 / max_iterations)
            let ratio = t_stop / self.temperature;
            if ratio > 0.0 && ratio < 1.0 {
                ratio.powf(1.0 / self.max_iterations as f64)
            } else {
                0.99
            }
        } else {
            0.99
        }
    }

    fn update_avg_acceptance_rate(&mut self, accepted: bool, probability: f64) {
        let current_rate = if accepted { 1.0 } else { probability };
        let avg = self.avg_acceptance_rate.get_or_insert(current_rate);
        *avg = self.acceptance_smoothing_factor * (*avg)
            + (1.0 - self.acceptance_smoothing_factor) * current_rate;
    }

    fn update_temperature(&mut self, current_score: f64, neighbor_score: f64) {
        let delta = (neighbor_score - current_score).abs();

        let avg_delta = self.avg_delta_fitness.get_or_insert(delta);
        *avg_delta = self.delta_fitness_smoothing_factor * (*avg_delta)
            + (1.0 - self.delta_fitness_smoothing_factor) * delta;

        // If not yet warmed up or just started, we might adjust temperature dynamically
        // but here we follow the reference: update based on avg delta and avg acceptance
        if let Some(avg_rate) = self.avg_acceptance_rate {
            if avg_rate > 0.0 && avg_rate < 1.0 {
                let new_temp = -(*avg_delta) / avg_rate.ln();
                // self.temperature = new_temp.max(self.temperature);
                // Reference logic: maintain high temp during warming?
                // Actually reference does: self.temperature = new_temp.max(self.temperature);
                // This effectively "warms up" if the calculated temp is higher.
                if !self.has_attained_initial_rate {
                    self.temperature = new_temp.max(self.temperature);
                }
            }
        }
    }

    fn start_condition_met(&mut self) -> bool {
        if self.has_attained_initial_rate {
            return true;
        }
        if self.avg_acceptance_rate.unwrap_or(0.0) > self.initial_acceptance_rate {
            self.has_attained_initial_rate = true;
            return true;
        }
        false
    }

    fn acceptance_probability(&self, current_score: f64, neighbor_score: f64) -> f64 {
        if neighbor_score < current_score {
            1.0
        } else {
            // Normalized acceptance probability
            // exp( factor * (current - neighbor) / (T * current) )
            // Note: (current - neighbor) is negative here.

            // Safety: if current_score is 0, avoid division by zero.
            let denom = if current_score.abs() < 1e-9 {
                1e-9
            } else {
                current_score
            };

            (self.acceptance_probability_factor * (current_score - neighbor_score)
                / (self.temperature * denom))
                .exp()
        }
    }

    /// Optimize the given objective function using the provided neighborhood function.
    ///
    /// - `init_sol`: Initial solution.
    /// - `objective`: Function to evaluate a solution (returns f64, lower is better).
    /// - `neighborhood`: Function to generate a neighbor from a solution (takes P, returns new P).
    pub fn optimize<FObj, FNeigh>(
        &mut self,
        init_sol: P,
        mut objective: FObj,
        neighborhood: FNeigh,
    ) -> (P, f64)
    where
        FObj: FnMut(&P) -> f64,
        FNeigh: Fn(&P) -> P,
    {
        self.reset();

        let mut current_sol = init_sol.clone();
        let mut current_score = objective(&current_sol);

        let mut best_sol = current_sol.clone();
        let mut best_score = current_score;

        // Initial evaluation for warming updates
        // We do a loop for max_iterations, but we might spend some iterations warming up.
        // The reference counts warming iterations towards max_iterations?
        // Reference: iteration increments only if start_condition_met().

        let mut total_loops = 0;

        // We will loop until self.iteration >= self.max_iterations
        // BUT we need a safeguard against infinite warming.
        let max_warming_loops = self.max_iterations * 2;

        while self.iteration < self.max_iterations && total_loops < max_warming_loops {
            total_loops += 1;

            let neighbor = neighborhood(&current_sol);
            let neighbor_score = objective(&neighbor);

            let prob = self.acceptance_probability(current_score, neighbor_score);
            let accepted = prob > self.rng.f64(); // fastrand f64 is [0, 1)

            self.update_avg_acceptance_rate(accepted, prob);

            if accepted {
                current_sol = neighbor;
                current_score = neighbor_score;

                if current_score < best_score {
                    best_sol = current_sol.clone();
                    best_score = current_score;
                }
            }

            // Temperature update logic
            if self.start_condition_met() {
                // If just finished warming
                if self.iteration == 0 {
                    self.cooling_rate = self.calculate_cooling_rate();
                }

                self.temperature *= self.cooling_rate;
                self.iteration += 1;
            } else {
                // Warming phase
                self.update_temperature(current_score, neighbor_score);
            }
        }

        (best_sol, best_score)
    }
}

/// A helper neighborhood function for layout optimization using fastrand.
///
/// It takes a vector of usizes (representing dimensions like [rows, cols])
/// and randomly perturbs one of them by +1 or -1, ensuring it stays >= 1.
pub fn layout_neighborhood(params: &Vec<usize>) -> Vec<usize> {
    let mut new_params = params.clone();

    if new_params.is_empty() {
        return new_params;
    }

    let idx = fastrand::usize(0..new_params.len());
    let change = if fastrand::bool() { 1 } else { -1 };

    // Apply change with boundary check (min 1)
    let val = new_params[idx] as isize + change;
    new_params[idx] = if val < 1 { 1 } else { val as usize };

    new_params
}

/// A helper neighborhood function for layout optimization that preserves total capacity.
/// Invariant: sum(cols * rows) remains constant (or >= target if we allowed over-capacity, but let's aim for constant).
///
/// Moves:
/// 1. Reshape a single pattern: Find new factors for (cols * rows) that are close to current aspect ratio.
/// 2. Transfer capacity: Decrease one pattern's area by k, Increase another by k.
pub fn constrained_layout_neighborhood(
    params: &(Vec<usize>, Vec<usize>),
) -> (Vec<usize>, Vec<usize>) {
    let mut new_cols = params.0.clone();
    let mut new_rows = params.1.clone();

    if new_cols.len() != new_rows.len() || new_cols.is_empty() {
        return (new_cols, new_rows);
    }

    let nb_patterns = new_cols.len();

    // Choose move type
    let move_type = fastrand::u8(0..2);

    match move_type {
        0 => {
            // Move 1: Reshape a single pattern
            if nb_patterns > 0 {
                let p_idx = fastrand::usize(0..nb_patterns);

                let cols = new_cols[p_idx];
                let rows = new_rows[p_idx];
                let area = cols * rows;

                // Find factors of area
                let factors = get_factors(area);
                if factors.len() > 1 {
                    // Pick a random factor as new cols
                    let mut tries = 0;
                    let mut new_c = cols;
                    // Try to pick a DIFFERENT factor
                    while new_c == cols && tries < 5 {
                        new_c = factors[fastrand::usize(0..factors.len())];
                        tries += 1;
                    }

                    if new_c != 0 {
                        let new_r = area / new_c;
                        new_cols[p_idx] = new_c;
                        new_rows[p_idx] = new_r;
                    }
                }
            }
        }
        1 => {
            // Move 2: Transfer capacity between two patterns
            if nb_patterns > 1 {
                let p1 = fastrand::usize(0..nb_patterns);
                let mut p2 = fastrand::usize(0..nb_patterns);
                let mut loop_protect = 0;
                while p1 == p2 && loop_protect < 10 {
                    p2 = fastrand::usize(0..nb_patterns);
                    loop_protect += 1;
                }

                if p1 != p2 {
                    let area1 = new_cols[p1] * new_rows[p1];
                    let area2 = new_cols[p2] * new_rows[p2];

                    if area1 > 1 {
                        // Transfer from p1 to p2
                        let transfer = 1;
                        let new_area1 = area1 - transfer;
                        let new_area2 = area2 + transfer;

                        // We need to reshape p1 and p2 to match new areas
                        let factors1 = get_factors(new_area1);
                        if !factors1.is_empty() {
                            let nc1 = factors1[fastrand::usize(0..factors1.len())];
                            let nr1 = new_area1 / nc1;

                            let factors2 = get_factors(new_area2);
                            if !factors2.is_empty() {
                                let nc2 = factors2[fastrand::usize(0..factors2.len())];
                                let nr2 = new_area2 / nc2;

                                // Apply
                                new_cols[p1] = nc1;
                                new_rows[p1] = nr1;
                                new_cols[p2] = nc2;
                                new_rows[p2] = nr2;
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }

    (new_cols, new_rows)
}

fn get_factors(n: usize) -> Vec<usize> {
    let mut factors = Vec::new();
    // Safety check for n=0 although we try to avoid it
    if n == 0 {
        return vec![];
    }
    let sqrt = (n as f64).sqrt() as usize;
    for i in 1..=sqrt {
        if n % i == 0 {
            factors.push(i);
            if i * i != n {
                factors.push(n / i);
            }
        }
    }
    factors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sa_simple_minimization() {
        // Minimize (x-10)^2
        let mut sa = SimulatedAnnealing::<f64>::default_config(1000);

        let initial_x = 0.0;
        let objective = |x: &f64| (x - 10.0).powi(2);
        let neighborhood = |x: &f64| {
            // Simple Gaussian-like perturbation
            x + (fastrand::f64() - 0.5) * 2.0
        };

        let (best_x, best_score) = sa.optimize(initial_x, objective, neighborhood);

        println!("Best x: {}, Best score: {}", best_x, best_score);
        assert!((best_x - 10.0).abs() < 1.0); // Should be reasonably close
        assert!(best_score < 1.0);
    }

    #[test]
    fn test_layout_neighborhood() {
        let layout = vec![5, 5];
        for _ in 0..100 {
            let new_layout = layout_neighborhood(&layout);
            assert_eq!(new_layout.len(), 2);
            // Check that only 1 element changed by 1
            let diff: i32 = layout
                .iter()
                .zip(new_layout.iter())
                .map(|(a, b)| (*a as i32 - *b as i32).abs())
                .sum();

            assert!(diff <= 1);
        }
    }
}
