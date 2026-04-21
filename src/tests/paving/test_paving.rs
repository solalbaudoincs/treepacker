#[cfg(test)]
mod tests {
    use crate::prelude::Configuration;
    use crate::utils::{Border, PRECISION, Paving};
    use crate::visualisation::plot_config;

    #[test]
    fn test_pave_optimal_split_with_visualization() {
        println!("\n=== Test avec visualisation pour chaque bord ===\n");

        // Créer le dossier src/tests/paving s'il n'existe pas
        std::fs::create_dir_all("src/tests/paving").ok();

        // 1. Créer une config initiale
        let pattern_init = Paving::create_initial_pattern_config((0.0, 180.0), 0.0, PRECISION);

        let mut paving_init = Paving::new(100, PRECISION);
        let mut base_config = Configuration::new(vec![]);
        let mut tree_buffer = Vec::new();
        let mut scratch_config = Configuration::default();
        paving_init.pave_optimal_square(
            &pattern_init,
            &mut base_config,
            &mut scratch_config,
            &mut tree_buffer,
        );

        let initial_count = base_config.forest.len();
        let (base_width, base_height) = base_config.bounding_box_dimensions();
        println!(
            "Config initiale: {} arbres, dims: {:.2} x {:.2}",
            initial_count, base_width, base_height
        );

        // Visualiser la config initiale
        plot_config(
            &base_config,
            "src/tests/paving/test_optimal_split_0_initial.png",
        )
        .expect("Failed to plot initial config");
        println!(
            "✓ Visualisation initiale sauvegardée: src/tests/paving/test_optimal_split_0_initial.png\n"
        );

        // Tester chaque bord avec le même pattern
        let borders = [
            (Border::Top, "top"),
            (Border::Right, "right"),
            (Border::Bottom, "bottom"),
            (Border::Left, "left"),
        ];

        // Pattern unique pour tous les bords
        let pattern_to_add = Paving::create_initial_pattern_config((0.0, 180.0), 0.1, PRECISION);

        // Visualiser le pattern
        plot_config(
            &pattern_to_add,
            "src/tests/paving/test_optimal_split_pattern.png",
        )
        .expect("Failed to plot pattern");
        println!("✓ Pattern sauvegardé: src/tests/paving/test_optimal_split_pattern.png\n");

        for (i, (border, name)) in borders.iter().enumerate() {
            println!("--- Test Border::{:?} ({}) ---", border, name);

            let mut config = base_config.clone();

            let (pattern_width, pattern_height) = pattern_to_add.bounding_box_dimensions();
            println!(
                "Pattern: {} arbres, dims: {:.2} x {:.2}",
                pattern_to_add.forest.len(),
                pattern_width,
                pattern_height
            );

            // Faire un optimal split
            let nb_patterns_to_add = 12;
            println!(
                "Ajout de {} patterns ({} arbres)...",
                nb_patterns_to_add,
                nb_patterns_to_add * 2
            );

            let mut paving_add = Paving::new(nb_patterns_to_add * 2, PRECISION);
            paving_add.pave_optimal_split(
                nb_patterns_to_add,
                &pattern_to_add,
                &mut config,
                *border,
                &mut tree_buffer,
            );

            let final_count = config.forest.len();
            let (final_width, final_height) = config.bounding_box_dimensions();
            println!(
                "Config finale: {} arbres, dims: {:.2} x {:.2}",
                final_count, final_width, final_height
            );
            println!("Ajouté {} arbres", final_count - initial_count);

            // Visualiser la config finale pour ce bord
            let filename = format!("src/tests/paving/test_optimal_split_{}_{}.png", i + 1, name);
            plot_config(&config, &filename).unwrap_or_else(|_| panic!("Failed to plot {}", name));
            println!("✓ Visualisation sauvegardée: {}", filename);

            // Vérifications
            assert!(
                final_count > initial_count,
                "Des arbres doivent être ajoutés"
            );

            // Vérifier les collisions (on affiche juste un warning pour l'instant)
            if config.has_any_collision() {
                println!(
                    "⚠️  ATTENTION: Collisions détectées pour Border::{:?}",
                    border
                );
            }

            println!();
        }

        println!("✓ Test terminé! 6 visualisations sont disponibles:");
        println!("  - src/tests/paving/test_optimal_split_0_initial.png (base)");
        println!("  - src/tests/paving/test_optimal_split_pattern.png (pattern à ajouter)");
        println!("  - src/tests/paving/test_optimal_split_1_top.png");
        println!("  - src/tests/paving/test_optimal_split_2_right.png");
        println!("  - src/tests/paving/test_optimal_split_3_bottom.png");
        println!("  - src/tests/paving/test_optimal_split_4_left.png");
    }

    #[test]
    fn test_find_best_split_grid_layout_match_init() {
        println!("\n=== Test find_best_split_grid_layout exact match ===\n");

        let pattern = Paving::create_initial_pattern_config((0.0, 180.0), 0.0, PRECISION);
        let mut paving = Paving::new(100, PRECISION);

        // Define target dimensions (columns x rows)
        let target_cols = 5;
        let target_rows = 4;
        let total_patterns = target_cols * target_rows;

        println!("Building target grid {}x{}...", target_cols, target_rows);

        // Build the specific grid configuration using pave_rectangle
        // explicitely using the pattern we will test with
        let mut rect_config = Configuration::new(vec![]);
        let mut tree_buffer = Vec::new();
        paving.pave_rectangle(
            target_cols,
            target_rows,
            &pattern,
            &mut rect_config,
            &mut tree_buffer,
        );
        let (config_width, config_height) = rect_config.bounding_box_dimensions();

        println!(
            "Grid dimensions: val_x: {:.6}, val_y: {:.6}",
            config_width, config_height
        );

        // Test Border::Top (Horizontal stacking check)
        // Should find exactly target_cols columns
        let (found_cols_top, found_rows_top) = Paving::find_best_split_grid_layout(
            total_patterns,
            config_width,
            config_height,
            &pattern,
            Border::Top,
        );
        println!(
            "Border::Top found: cols={}, rows={}",
            found_cols_top, found_rows_top
        );

        // Test Border::Right (Vertical stacking check)
        // Should find exactly target_rows rows
        let (found_cols_right, found_rows_right) = Paving::find_best_split_grid_layout(
            total_patterns,
            config_width,
            config_height,
            &pattern,
            Border::Right,
        );
        println!(
            "Border::Right found: cols={}, rows={}",
            found_cols_right, found_rows_right
        );

        assert_eq!(
            found_cols_top, target_cols,
            "Border::Top should find exact column count"
        );
        assert_eq!(
            found_rows_top, target_rows,
            "Border::Top should find exact row count"
        );

        assert_eq!(
            found_rows_right, target_rows,
            "Border::Right should find exact row count"
        );
        assert_eq!(
            found_cols_right, target_cols,
            "Border::Right should find exact column count"
        );

        println!("✓ precise grid layout matching succeeded");
    }
}
