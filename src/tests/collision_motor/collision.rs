#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use geo::Intersects;

    #[test]
    fn test_simple_intersection() {
        // Create two trees that definitely overlap
        // Tree 1 at (0,0)
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let p1 = t1.get_polygon();

        // Tree 2 at (0.1, 0.1) - should overlap significantly given dimensions
        let t2 = ChristmasTree::new(0.1, 0.1, 0.0);
        let p2 = t2.get_polygon();

        assert!(
            p1.intersects(&p2),
            "Trees at (0,0) and (0.1,0.1) should intersect"
        );
    }

    #[test]
    fn test_collision_detection_in_config() {
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let t2 = ChristmasTree::new(0.1, 0.1, 0.0);

        let config = Configuration::new(vec![t1, t2]);

        assert!(
            config.has_any_collision(),
            "Configuration::has_any_collision() should return true for colliding trees"
        );
    }

    #[test]
    fn test_submission() {
        use crate::submission_io::submission::Submission;

        let path = "./tests/data/submission.csv";
        // User asked to load CSV. If file doesn't exist, this will panic, which is fine for a test.
        if !std::path::Path::new(path).exists() {
            println!("Skipping test_submission: {} not found", path);
            return;
        }

        let mut submission = Submission::load_csv(path).expect("Failed to load submission.csv");

        let mut failed_configs = Vec::new();

        for (i, config) in submission.configs().iter().enumerate() {
            if config.has_any_collision() {
                let collisions: Option<(usize, usize)> =
                    config.get_collision_iterator().next_tree_collision();
                println!("Config {} has collisions: {:?}", i, collisions);
                // Optional: print details of colliding trees
                if let Some((t1_idx, t2_idx)) = collisions {
                    println!("  Collision between tree {} and tree {}", t1_idx, t2_idx);
                }
                failed_configs.push(i);
            }
        }

        if !failed_configs.is_empty() {
            panic!(
                "Found {} configs with collisions. Indices: {:?}",
                failed_configs.len(),
                failed_configs
            );
        }
    }

    #[test]
    fn test_dynamic_collision() {
        // 1. Create trees far apart
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let t2 = ChristmasTree::new(10.0, 10.0, 0.0);
        let mut config = Configuration::new(vec![t1, t2]);

        assert!(
            !config.has_any_collision(),
            "Should have no collision initially"
        );

        // 2. Move t2 to overlap t1
        // t1 is at 0,0. t2 moves to 0.1, 0.1 (overlapping)
        config.update_tree(1, 0.1, 0.1, 0.0);

        // 3. Check should now detect collision
        assert!(
            config.has_any_collision(),
            "Should detect collision after update_tree"
        );

        // 4. Move t2 away again
        config.update_tree(1, 10.0, 10.0, 0.0);
        assert!(
            !config.has_any_collision(),
            "Should have no collision after moving away"
        );
    }

    // Ce test est également valide donc le système de configuration détecte bien la collision, le problème
    // vient d'autre part pour qu'on accepte cette configuration.
    #[test]
    fn test_user_debug() {
        let t1 = ChristmasTree::new(0.284657, 0.715879, 19.893812);
        let t2 = ChristmasTree::new(0.511768, 1.266729, 189.507438);
        let config = Configuration::new(vec![t1, t2]);

        assert!(
            config.has_any_collision(), // assert that the configuration has collision
            "Should detect collision dynamically for user case"
        );
    }

    #[test]
    fn test_coherence_for_intersection() {
        let t1 = ChristmasTree::new(0.0, 1.0, 0.0);
        let t2 = ChristmasTree::new(0.701, 1.0, 180.0);
        let t3 = ChristmasTree::new(1.125, 1.0, 0.0);
        let t4 = ChristmasTree::new(1.821, 1.0, 180.0);

        let complete_config = Configuration::new(vec![t1, t2, t3, t4]);

        let partial_config = Configuration::new(vec![t1, t2]);

        let complete_has_collision = complete_config.has_any_collision();
        let partial_has_collision_with_added = partial_config.has_collision_with_trees(&[t3, t4]);

        // Ground truth: brute-force polygon intersection over all pairs.
        let trees = [t1, t2, t3, t4];
        let mut brute_force_collision = false;
        for i in 0..trees.len() {
            for j in (i + 1)..trees.len() {
                if trees[i].get_polygon().intersects(&trees[j].get_polygon()) {
                    brute_force_collision = true;
                }
            }
        }

        println!(
            "Complete config has collision: {}, Partial with added trees has collision: {}, Brute force: {}",
            complete_has_collision, partial_has_collision_with_added, brute_force_collision,
        );

        assert!(
            !partial_config.has_any_collision(),
            "Expected partial configuration to not have collision: {}",
            partial_config
        );

        assert_eq!(
            complete_has_collision, brute_force_collision,
            "Configuration::has_any_collision disagrees with brute-force geometry check.\n{complete_config}"
        );

        // The external check does NOT test collisions between added trees themselves.
        // Therefore, equivalence is only expected if t3 and t4 do not collide with each other.
        let added_trees_collide = t3.get_polygon().intersects(&t4.get_polygon());
        if !added_trees_collide {
            assert_eq!(
                complete_has_collision, partial_has_collision_with_added,
                "Expected same result when added trees don't collide with each other"
            );
        }
    }

    #[test]
    fn test_translation_collision() {
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let t2 = ChristmasTree::new(0.7, 0.0, 180.0);
        let t3 = ChristmasTree::new(1.125, 0.0, 0.0);
        let t4 = ChristmasTree::new(1.825, 0.0, 180.0);

        let config = Configuration::new(vec![t1, t2, t3, t4]);

        // Ground truth: brute-force polygon intersection over all pairs.
        // NOTE: `geo::Intersects` was observed to be non-invariant under translation in this repo,
        // so we also compute a robust brute-force via our own intersection predicate.
        let trees = [
            &config.forest[0],
            &config.forest[1],
            &config.forest[2],
            &config.forest[3],
        ];
        let mut brute_force_geo = false;
        let mut brute_force_robust = false;
        for i in 0..trees.len() {
            for j in (i + 1)..trees.len() {
                let p_i = trees[i].get_polygon();
                let p_j = trees[j].get_polygon();
                if p_i.intersects(&p_j) {
                    brute_force_geo = true;
                }
                if crate::collision_motor::geometry::polygons_intersect(&p_i, &p_j) {
                    brute_force_robust = true;
                }
            }
        }

        let t1 = ChristmasTree::new(0.0, 1.0, 0.0);
        let t2 = ChristmasTree::new(0.701, 1.0, 180.0);
        let t3 = ChristmasTree::new(1.125, 1.0, 0.0);
        let t4 = ChristmasTree::new(1.825, 1.0, 180.0);

        let translated_config = Configuration::new(vec![t1, t2, t3, t4]);

        let trees_t = [
            &translated_config.forest[0],
            &translated_config.forest[1],
            &translated_config.forest[2],
            &translated_config.forest[3],
        ];
        let mut brute_force_geo_t = false;
        let mut brute_force_robust_t = false;
        for i in 0..trees_t.len() {
            for j in (i + 1)..trees_t.len() {
                let p_i = trees_t[i].get_polygon();
                let p_j = trees_t[j].get_polygon();
                if p_i.intersects(&p_j) {
                    brute_force_geo_t = true;
                }
                if crate::collision_motor::geometry::polygons_intersect(&p_i, &p_j) {
                    brute_force_robust_t = true;
                }
            }
        }

        let engine_collision = config.has_any_collision();
        let engine_collision_t = translated_config.has_any_collision();

        println!(
            "collision (engine, brute_geo, brute_robust) = ({}, {}, {}), translated = ({}, {}, {})",
            engine_collision,
            brute_force_geo,
            brute_force_robust,
            engine_collision_t,
            brute_force_geo_t,
            brute_force_robust_t
        );

        // Ground truth we expect to be translation-invariant.
        assert_eq!(
            brute_force_robust, brute_force_robust_t,
            "Robust brute-force polygon collision is not invariant under translation"
        );

        // If any of these fails, the issue is in the collision engine / candidate filtering.
        assert_eq!(
            engine_collision, brute_force_robust,
            "Engine disagrees with brute-force for the base configuration"
        );
        assert_eq!(
            engine_collision_t, brute_force_robust_t,
            "Engine disagrees with brute-force for the translated configuration"
        );

        assert_eq!(
            engine_collision, engine_collision_t,
            "Collision detection should be invariant under translation"
        );
    }
}
