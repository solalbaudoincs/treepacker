use super::{Neighborhood, NeighborhoodRegistry};
use crate::eval::Evaluator;
use crate::prelude::Configuration;
use rand::Rng;
use rand::rngs::StdRng;

/// Multi-armed bandit neighborhood that adaptively tunes probabilities
/// to minimize the score of generated neighbors using UCB1 algorithm.
#[derive(Clone)]
pub struct BanditNeighborhood<E: Evaluator> {
    neighborhoods: Vec<NeighborhoodRegistry>,
    /// Total reward (negative delta score) accumulated for each arm
    rewards: Vec<f64>,
    /// Number of times each arm has been pulled
    counts: Vec<usize>,
    /// Total number of iterations
    total_count: usize,
    /// Exploration parameter (higher = more exploration)
    exploration_factor: f64,
    /// Last selected arm index (to update rewards after evaluation)
    last_arm: Option<usize>,
    /// Score of the configuration before the last move
    last_score: Option<f64>,
    discount_factor: f64,
    evaluator: E,
}

impl<E: Evaluator> BanditNeighborhood<E> {
    /// Create a new BanditNeighborhood with equiprobable initial weights.
    /// Takes the same parameter format as RandomNeighborhood for compatibility,
    /// but ignores the probability values and starts equiprobable.
    pub fn new(
        params: Vec<(NeighborhoodRegistry, f64)>,
        discount_factor: f64,
        evaluator: E,
    ) -> Self {
        let n = params.len();
        let neighborhoods: Vec<NeighborhoodRegistry> = params.into_iter().map(|(n, _)| n).collect();

        BanditNeighborhood {
            neighborhoods,
            rewards: vec![0.0; n],
            counts: vec![0; n],
            total_count: 0,
            exploration_factor: 2.0_f64.sqrt(), // Standard UCB1 exploration factor
            last_arm: None,
            last_score: None,
            discount_factor,
            evaluator,
        }
    }

    /// Update the reward for the last selected arm based on score improvement
    pub fn update_reward(&mut self, new_score: f64, old_score: f64, arm: usize) {
        // Reward is the improvement (negative delta means better)
        // We want to maximize improvement, so reward = old_score - new_score
        let reward = old_score - new_score;

        // Normalize reward to [0, 1] range using sigmoid-like transformation
        // This helps with UCB1 which assumes rewards in [0, 1]
        let normalized_reward = 1.0 / (1.0 + (-reward).exp());
        self.rewards[arm] = self.discount_factor * self.rewards[arm] + normalized_reward;
    }

    /// Calculate UCB1 score for an arm
    fn ucb1_score(&self, arm: usize) -> f64 {
        if self.counts[arm] == 0 {
            return f64::INFINITY; // Ensure unexplored arms are tried first
        }

        let avg_reward = self.rewards[arm] / self.counts[arm] as f64;
        let exploration_bonus = self.exploration_factor
            * ((self.total_count as f64).ln() / self.counts[arm] as f64).sqrt();

        avg_reward + exploration_bonus
    }

    /// Select the best arm using UCB1
    fn select_arm(&self, rng: &mut StdRng) -> usize {
        // If any arm hasn't been tried, pick randomly among untried arms
        let untried: Vec<usize> = self
            .counts
            .iter()
            .enumerate()
            .filter(|&(_, c)| *c == 0)
            .map(|(i, _)| i)
            .collect();

        if !untried.is_empty() {
            return untried[rng.random_range(0..untried.len())];
        }

        // Otherwise, select arm with highest UCB1 score
        let mut best_arm = 0;
        let mut best_score = f64::NEG_INFINITY;

        for arm in 0..self.neighborhoods.len() {
            let score = self.ucb1_score(arm);
            if score > best_score {
                best_score = score;
                best_arm = arm;
            }
        }

        best_arm
    }

    /// Get current estimated probabilities based on average rewards
    pub fn get_probabilities(&self) -> Vec<f64> {
        let avg_rewards: Vec<f64> = self
            .rewards
            .iter()
            .zip(self.counts.iter())
            .map(|(&r, &c)| if c > 0 { r / c as f64 } else { 0.5 })
            .collect();

        let sum: f64 = avg_rewards.iter().sum();
        if sum > 0.0 {
            avg_rewards.iter().map(|&r| r / sum).collect()
        } else {
            vec![1.0 / self.neighborhoods.len() as f64; self.neighborhoods.len()]
        }
    }
}

impl<E: Evaluator> Neighborhood for BanditNeighborhood<E> {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        // Update reward from previous iteration if applicable
        let current_score = self.evaluator.evaluate(config);

        // Select arm using UCB1
        let arm = self.select_arm(rng);
        // Update tracking
        self.counts[arm] += 1;
        self.total_count += 1;
        self.last_arm = Some(arm);
        self.last_score = Some(current_score);

        // Generate neighbor using selected neighborhood
        self.neighborhoods[arm].get_neighbor(config, rng);

        self.update_reward(self.evaluator.evaluate(config), current_score, arm);
    }
    fn get_stats(&self) -> String {
        let probs = self.get_probabilities();
        let mut stats = String::new();
        for (i, neighborhood) in self.neighborhoods.iter().enumerate() {
            let count = self.counts[i];
            let reward = self.rewards[i];
            let avg_reward = if count > 0 {
                reward / count as f64
            } else {
                0.0
            };
            stats.push_str(&format!(
                "Neighborhood {}: Count = {}, Total Reward = {:.4}, Avg Reward = {:.4}, Estimated Prob = {:.4}\n",
                neighborhood.name(),
                count,
                reward,
                avg_reward,
                probs[i],
            ));
        }
        stats
    }
    fn name(&self) -> String {
        format!(
            "BanditNeighborhood({})",
            self.neighborhoods
                .iter()
                .map(|n| n.name())
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}
