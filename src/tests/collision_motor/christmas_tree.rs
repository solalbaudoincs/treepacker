#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use geo::Intersects;

    // Helper to format polygon as WKT (Well-Known Text) for visualization
    fn to_wkt(poly: &geo::Polygon<f64>) -> String {
        let exterior = poly.exterior();
        let points: Vec<String> = exterior
            .0
            .iter()
            .map(|c| format!("{} {}", c.x, c.y))
            .collect();
        format!("POLYGON(({}))", points.join(", "))
    }

    #[test]
    fn test_visualize_polygon() {
        let t1 = ChristmasTree::new(0.0, 0.301042, -45.005365);
        let p1 = t1.get_polygon();
        println!("\n--- Tree Polygon WKT (Paste into https://clyag.github.io/WKT-Playground/) ---");
        println!("{}", to_wkt(&p1));
        println!("----------------------------------------------------------------------------\n");
    }

    #[test]
    fn test_simple_intersection() {
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let p1 = t1.get_polygon();

        // Tree 2 at (0.1, 0.1) - should overlap significantly given dimensions
        let t2 = ChristmasTree::new(0.1, 0.1, 0.0);
        let p2 = t2.get_polygon();

        assert!(
            p1.intersects(&p2),
            "Trees at (0,0) and (0.1,0.1) should intersect. \nDebug WKT T1: {}\nDebug WKT T2: {}",
            to_wkt(&p1),
            to_wkt(&p2)
        );
    }

    // Regression case: this pair used to be accepted by the submission
    // pipeline while `geo::Intersects` still flags it as overlapping.
    #[test]
    fn test_user_debug_collision() {
        let t1 = ChristmasTree::new(0.284657, 0.715879, 19.893812);
        let t2 = ChristmasTree::new(0.511768, 1.266729, 189.507438);

        let p1 = t1.get_polygon();
        let p2 = t2.get_polygon();

        println!("T1 WKT: {}", to_wkt(&p1));
        println!("T2 WKT: {}", to_wkt(&p2));

        let intersects = p1.intersects(&p2);
        println!("Intersects: {}", intersects);
        assert!(
            intersects,
            "User detected collision visually, so Rust should detect it too."
        );
    }
}
