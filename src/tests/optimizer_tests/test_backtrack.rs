#[cfg(test)]
mod tests {
    use crate::optimizer::BacktrackingSolver;
    use crate::prelude::*;
    use crate::utils::{Border, PRECISION, Paving};
    use crate::visualisation::plot_config;

    fn init_config_pattern() -> Configuration {
        let dy = 0.0629;
        Paving::create_initial_pattern_config((291.50, 291.50 + 180.0), dy, PRECISION)
    }

    #[test]
    fn remove_trees() -> Result<(), Box<dyn std::error::Error>> {
        let nb_trees = 180;
        let max_steps = 10;
        let step_size = 0.1;

        // 1. Manually initialize buffer
        let config_pattern = init_config_pattern();
        let mut config_buffer = Configuration::default();

        // Fill buffer using Paving (mimic what was likely intended or done before)
        // The old test called `backtracking.initialize(&config_pattern, nb_trees, PRECISION);`
        // We can replicate initialization logic: pave optimal square then split?
        // Or just pave something simple.
        let mut paving = Paving::new(nb_trees, PRECISION);
        let mut scratch_config = Configuration::default();
        let mut tree_buffer = Vec::new();
        paving.pave_optimal_square(
            &config_pattern,
            &mut config_buffer,
            &mut scratch_config,
            &mut tree_buffer,
        );

        let mut backtracking = BacktrackingSolver::new(nb_trees, max_steps, step_size, 50, 42);

        plot_config(&config_buffer, "src/tests/solver/before_remove_trees.png")?;
        println!("config before removing trees: {}", config_buffer);

        // 2. Call remove_trees with explicit buffer
        let _nb_removed = backtracking.remove_trees(Border::Left, &mut config_buffer);

        plot_config(&config_buffer, "src/tests/solver/after_remove_trees.png")?;
        println!("config after removing trees: {}", config_buffer);

        assert!(config_buffer.forest.len() < nb_trees);

        Ok(())
    }
}
