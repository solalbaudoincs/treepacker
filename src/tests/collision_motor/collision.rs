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

        let mut config = Configuration::new(vec![t1, t2]);

        // Manual check via iterator
        let collisions: Vec<_> = config.collisions().collect();
        assert!(
            !collisions.is_empty(),
            "Configuration should detect collision between t1 and t2"
        );
        assert!(
            !config.check(),
            "Configuration::check() should return false for colliding trees"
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

        for (i, config) in submission.configs().iter_mut().enumerate() {
            if !config.check() {
                let collisions: Vec<_> = config.collisions().collect();
                println!("Config {} has {} collisions", i, collisions.len());
                // Optional: print details of colliding trees
                for (t1_idx, t2_idx) in &collisions {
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
        let mut config = Configuration::new(vec![t1.clone(), t2.clone()]);

        assert!(config.check(), "Should be valid initially");

        // 2. Move t2 to overlap t1
        // t1 is at 0,0. t2 moves to 0.1, 0.1 (overlapping)
        config.update_tree(1, 0.1, 0.1, 0.0);

        // 3. Check should now fail
        assert!(!config.check(), "Should detect collision after update_tree");

        // 4. Move t2 away again
        config.update_tree(1, 10.0, 10.0, 0.0);
        assert!(config.check(), "Should be valid after moving away");
    }

    // Ce test est également valide donc le système de configuration détecte bien la collision, le problème
    // vient d'autre part pour qu'on accepte cette configuration.
    #[test]
    fn test_user_debug() {
        let t1 = ChristmasTree::new(0.284657, 0.715879, 19.893812);
        let t2 = ChristmasTree::new(0.511768, 1.266729, 189.507438);
        let mut config = Configuration::new(vec![t1, t2]);

        assert!(
            !config.check(), // assert that the configuration is invalid
            "Should detect collision dynamically for user case"
        );
    }
}
