use geo::{BoundingRect, Intersects, LineString, Polygon, Rotate, Translate, coord};
use rstar::{AABB, RTree, RTreeObject};
use serde::Serialize;
use std::{error::Error, f64::INFINITY};

// --- STRUCTURES DE BASE ---

#[derive(Debug, Clone)]
pub struct ChristmasTree {
    pub center_x: f64,
    pub center_y: f64,
    pub angle: f64,
}

impl ChristmasTree {
    pub fn new(center_x: f64, center_y: f64, angle: f64) -> Self {
        Self { center_x, center_y, angle }
    }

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
            coord! { x: top_w / 2.0, y: tier_1_y },
            coord! { x: top_w / 4.0, y: tier_1_y },
            coord! { x: mid_w / 2.0, y: tier_2_y },
            coord! { x: mid_w / 4.0, y: tier_2_y },
            coord! { x: base_w / 2.0, y: base_y },
            coord! { x: trunk_w / 2.0, y: base_y },
            coord! { x: trunk_w / 2.0, y: trunk_bottom_y },
            coord! { x: -trunk_w / 2.0, y: trunk_bottom_y },
            coord! { x: -trunk_w / 2.0, y: base_y },
            coord! { x: -base_w / 2.0, y: base_y },
            coord! { x: -mid_w / 4.0, y: tier_2_y },
            coord! { x: -mid_w / 2.0, y: tier_2_y },
            coord! { x: -top_w / 4.0, y: tier_1_y },
            coord! { x: -top_w / 2.0, y: tier_1_y },
            coord! { x: 0.0, y: tip_y },
        ];

        let poly = Polygon::new(LineString::new(coords_orig), vec![]);
        let rotated = poly.rotate_around_point(self.angle, coord! { x: 0.0, y: 0.0 }.into());
        rotated.translate(self.center_x, self.center_y)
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
    fn new(index: usize, polygon: Polygon<f64>) -> Self {
        let rect = polygon.bounding_rect().expect("Polygon should have a bounding rect");
        let envelope = AABB::from_corners(
            [rect.min().x - 1e-9, rect.min().y - 1e-9],
            [rect.max().x + 1e-9, rect.max().y + 1e-9],
        );
        Self { index, polygon, envelope }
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

// --- CONFIGURATION PRINCIPALE ---

#[derive(Clone)]
pub struct Configuration {
    pub forest: Vec<ChristmasTree>,
    pub n: usize,
    pub wrappers: Vec<TreeWrapper>,
    rtree: RTree<TreeWrapper>, 
}

impl Configuration {
    pub fn new(forest: Vec<ChristmasTree>, n: usize) -> Self {
        let wrappers: Vec<TreeWrapper> = forest.iter()
            .enumerate()
            .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
            .collect();
        
        let rtree = RTree::bulk_load(wrappers.clone());

        Self {
            forest,
            n,
            wrappers,
            rtree,
        }
    }

    /// Modifie un arbre et met à jour le R-Tree incrémentalement.
    /// C'est beaucoup plus rapide que de tout reconstruire.
    pub fn update_tree(&mut self, index: usize, new_x: f64, new_y: f64, new_angle: f64) {
        // 1. Récupérer l'ancienne version pour la supprimer du RTree
        let old_wrapper = self.wrappers[index].clone();
        self.rtree.remove(&old_wrapper);

        // 2. Mettre à jour la forêt
        self.forest[index].center_x = new_x;
        self.forest[index].center_y = new_y;
        self.forest[index].angle = new_angle;

        // 3. Créer le nouveau wrapper et l'insérer
        let new_poly = self.forest[index].get_polygon();
        let new_wrapper = TreeWrapper::new(index, new_poly);
        self.wrappers[index] = new_wrapper.clone();
        self.rtree.insert(new_wrapper);
    }

    pub fn bounding_box_dimensions(&self) -> (f64, f64) {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for wrapper in self.rtree.iter() {
            let envelope = wrapper.envelope();
            min_x = min_x.min(envelope.lower()[0]);
            min_y = min_y.min(envelope.lower()[1]);
            max_x = max_x.max(envelope.upper()[0]);
            max_y = max_y.max(envelope.upper()[1]);
        }

        if min_x == f64::INFINITY {
            (0.0, 0.0)
        } else {
            (max_x - min_x, max_y - min_y)
        }
    }

    pub fn square_bounding_box_area(&self) -> f64 {
        let (width, height) = self.bounding_box_dimensions();
        let side = width.max(height);
        side * side
    }

    pub fn check(&self) -> bool {
        self.collisions().next().is_none()
    }

    // Crée un nouvel itérateur basé sur l'état actuel de la configuration
    pub fn collisions(&self) -> CollisionIterator<'_> {
        CollisionIterator::new(self)
    }

    pub fn score(&self) -> f64 {
        if self.check() {
            let n = self.n as f64;
            let area = self.square_bounding_box_area();
            area / n
        } else {
            INFINITY
        }
    }
}

// --- ITERATEUR DE COLLISIONS ---

pub struct CollisionIterator<'a> {
    config: &'a Configuration,
    outer_idx: usize,
    inner_candidates: std::vec::IntoIter<&'a TreeWrapper>,
}

impl<'a> CollisionIterator<'a> {
    pub fn new(config: &'a Configuration) -> Self {
        let mut it = CollisionIterator {
            config,
            outer_idx: 0,
            inner_candidates: Vec::new().into_iter(),
        };
        it.load_candidates();
        it
    }

    fn load_candidates(&mut self) {
        if self.outer_idx < self.config.forest.len() {
            let wrapper = &self.config.wrappers[self.outer_idx];
            let envelope = wrapper.envelope();

            // On cherche dans le RTree stocké dans config
            let candidates: Vec<&TreeWrapper> = self.config.rtree
                .locate_in_envelope_intersecting(&envelope)
                .collect();
            
            self.inner_candidates = candidates.into_iter();
        }
    }
}

impl<'a> Iterator for CollisionIterator<'a> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // 1. Essayer le prochain candidat pour l'arbre courant
            if let Some(candidate) = self.inner_candidates.next() {
                // On ne vérifie que si l'index est supérieur pour éviter doublons et self-check
                if candidate.index > self.outer_idx {
                    let current_poly = &self.config.wrappers[self.outer_idx].polygon;
                    
                    if current_poly.intersects(&candidate.polygon) {
                        return Some((self.outer_idx, candidate.index));
                    }
                }
                continue;
            }

            // 2. Passer à l'arbre suivant
            self.outer_idx += 1;
            if self.outer_idx >= self.config.forest.len() {
                return None;
            }
            
            // Recharger les candidats pour le nouvel arbre
            self.load_candidates();
        }
    }
}


pub struct Submission(Vec<Configuration>);

#[derive(Serialize)]
struct SubmisionRecord {
    id: String,
    x: String,
    y: String,
    deg: String,
}

impl Submission {
    pub fn new(configs: Vec<Configuration>) -> Self {
        Submission(configs)
    }
    pub fn score(&self) -> f64 {
        self.0.iter().map(|config| config.score()).sum()
    }
    pub fn save_csv(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let mut wtr = csv::Writer::from_path(path)?;


        for (problem_idx, config) in self.0.iter().enumerate() {
            
            for (tree_idx, tree) in config.forest.iter().enumerate() {
                wtr.serialize(SubmisionRecord {
                    id: format!("{:03}_{}", problem_idx + 1, tree_idx),
                    x: format!("s{:.6}", tree.center_x),
                    y: format!("s{:.6}", tree.center_y),
                    deg: format!("s{:.6}", tree.angle),
                })?;
            }
        }

        wtr.flush()?;
        Ok(())
    }
}