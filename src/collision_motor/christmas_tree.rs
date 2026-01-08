use std::fmt;
use geo::{BoundingRect, LineString, Polygon, Rotate, Translate, coord};
use rstar::{AABB, RTreeObject};

pub const MAX_TREE_WIDTH: f64 = 0.7;
pub const MAX_TREE_HEIGHT: f64 = 0.8;

pub const TREE_RADIUS: f64 = 0.8;

// --- STRUCTURES DE BASE ---

#[derive(Debug, Copy, Clone)]
pub struct ChristmasTree {
    pub center_x: f64,
    pub center_y: f64,
    pub angle: f64,
}

impl ChristmasTree {
    pub fn new(center_x: f64, center_y: f64, angle: f64) -> Self {
        Self {
            center_x,
            center_y,
            angle,
        }
    }
}

impl fmt::Display for ChristmasTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ChristmasTree(x: {:.3}, y: {:.3}, angle: {:.3})",
            self.center_x, self.center_y, self.angle
        )
    }
}

impl Default for ChristmasTree {
    fn default() -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            angle: 0.0,
        }
    }
}

impl ChristmasTree {
    pub fn get_polygon(&self) -> Polygon<f64> {
        let trunk_w = 0.15;
        let trunk_h = 0.2;
        let base_w = 0.7;
        let mid_w = 0.4;
        let top_w = 0.25;
        let tip_y = 0.8;
        let tier_1_y = 0.5;
        let tier_2_y = 0.25;
        let base_y = 0.0;
        let trunk_bottom_y = -trunk_h;

        let coords_orig = vec![
            coord! { x: 0.0, y: tip_y },
            coord! { x: -top_w / 2.0, y: tier_1_y },
            coord! { x: -top_w / 4.0, y: tier_1_y },
            coord! { x: -mid_w / 2.0, y: tier_2_y },
            coord! { x: -mid_w / 4.0, y: tier_2_y },
            coord! { x: -base_w / 2.0, y: base_y },
            coord! { x: -trunk_w / 2.0, y: base_y },
            coord! { x: -trunk_w / 2.0, y: trunk_bottom_y },
            coord! { x: trunk_w / 2.0, y: trunk_bottom_y },
            coord! { x: trunk_w / 2.0, y: base_y },
            coord! { x: base_w / 2.0, y: base_y },
            coord! { x: mid_w / 4.0, y: tier_2_y },
            coord! { x: mid_w / 2.0, y: tier_2_y },
            coord! { x: top_w / 4.0, y: tier_1_y },
            coord! { x: top_w / 2.0, y: tier_1_y },
            coord! { x: 0.0, y: tip_y },
        ];

        let poly = Polygon::new(LineString::new(coords_orig), vec![]);
        let rotated = poly.rotate_around_point(self.angle, coord! { x: 0.0, y: 0.0 }.into());
        rotated.translate(self.center_x, self.center_y)
    }

    
    pub fn get_points(&self) -> Vec<(f64, f64)> {
        let polygon = self.get_polygon();
        polygon
            .exterior()
            .points()
            .map(|p| (p.x(), p.y()))
            .collect()
    }
}

// --- WRAPPER POUR RSTAR ---

#[derive(Clone, Debug)]
pub struct TreeWrapper {
    pub index: usize,
    pub polygon: Polygon<f64>,
    pub envelope: AABB<[f64; 2]>,
}

impl TreeWrapper {
    pub fn new(index: usize, polygon: Polygon<f64>) -> Self {
        let rect = polygon
            .bounding_rect()
            .expect("Polygon should have a bounding rect");
        let envelope = AABB::from_corners(
            [rect.min().x - f64::EPSILON, rect.min().y - f64::EPSILON],
            [rect.max().x + f64::EPSILON, rect.max().y + f64::EPSILON],
        );
        Self {
            index,
            polygon,
            envelope,
        }
    }
}

impl RTreeObject for TreeWrapper {
    type Envelope = AABB<[f64; 2]>;
    fn envelope(&self) -> Self::Envelope {
        self.envelope
    }
}

impl PartialEq for TreeWrapper {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}
