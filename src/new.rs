use geo::{BoundingRect, Intersects, LineString, Polygon, Rotate, Translate, unary_union, coord};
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
struct TreeWrapper {
    index: usize,
    polygon: Polygon<f64>,
    envelope: AABB<[f64; 2]>,
}

impl TreeWrapper {
    fn new(index: usize, polygon: Polygon<f64>) -> Self {
        let rect = polygon.bounding_rect().expect("Polygon should have a bounding rect");
        let envelope = AABB::from_corners(
            [rect.min().x, rect.min().y],
            [rect.max().x, rect.max().y],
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

// CRUCIAL : PartialEq est nécessaire pour que rstar puisse supprimer un objet (remove)
// On considère que deux wrappers sont égaux s'ils ont le même index.
impl PartialEq for TreeWrapper {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

// --- CONFIGURATION PRINCIPALE ---

pub struct Configuration {
    pub forest: Vec<ChristmasTree>,
    pub n: usize,
    // L'arbre R-Tree est maintenant persistant
    rtree: RTree<TreeWrapper>, 
}

impl Configuration {
    pub fn new(forest: Vec<ChristmasTree>, n: usize) -> Self {
        // Construction initiale unique (Coûteuse : O(N log N))
        let wrappers: Vec<TreeWrapper> = forest.iter()
            .enumerate()
            .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
            .collect();
        
        let rtree = RTree::bulk_load(wrappers);

        Self {
            forest,
            n,
            rtree,
        }
    }

    /// Modifie un arbre et met à jour le R-Tree incrémentalement.
    /// C'est beaucoup plus rapide que de tout reconstruire.
    pub fn update_tree(&mut self, index: usize, new_x: f64, new_y: f64, new_angle: f64) {
        // 1. Récupérer l'ancienne version pour construire le wrapper à supprimer
        // Note: On doit recalculer le polygone "ancien" pour retrouver son enveloppe exacte dans le R-tree
        let old_poly = self.forest[index].get_polygon();
        let old_wrapper = TreeWrapper::new(index, old_poly);

        // 2. Supprimer l'ancien wrapper du RTree
        // Rstar utilise PartialEq pour trouver l'objet. Notre PartialEq compare les index.
        self.rtree.remove(&old_wrapper);

        // 3. Mettre à jour la forêt (Source de vérité)
        self.forest[index].center_x = new_x;
        self.forest[index].center_y = new_y;
        self.forest[index].angle = new_angle;

        // 4. Insérer le nouveau wrapper dans le RTree
        let new_poly = self.forest[index].get_polygon();
        let new_wrapper = TreeWrapper::new(index, new_poly);
        self.rtree.insert(new_wrapper);
    }

    pub fn square_bounding_box_area(&self) -> f64 {
        // Note : On pourrait aussi optimiser cela en gardant une AABB globale
        // mais l'union unaire reste coûteuse de toute façon.
        let polygons: Vec<Polygon<f64>> = self.forest.iter().map(|t| t.get_polygon()).collect();
        let union = unary_union(&polygons);

        if let Some(bounding_rect) = union.bounding_rect() {
            let width = bounding_rect.max().x - bounding_rect.min().x;
            let height = bounding_rect.max().y - bounding_rect.min().y;
            let side = width.max(height);
            side * side
        } else {
            0.0
        }
    }

    pub fn check(&self) -> bool {
        // Vérifie s'il y a au moins une collision
        self.collisions().next().is_none()
    }

    // Crée un nouvel itérateur basé sur l'état actuel de la configuration
    pub fn collisions(&self) -> CollisionIterator {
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
            // On récupère le polygone "source" depuis la forêt ou via une map si on veut éviter le recalcul,
            // mais ici on peut interroger le RTree pour récupérer le wrapper stocké correspondant à outer_idx.
            // Cependant, le RTree ne permet pas l'accès aléatoire facile par index.
            // Le plus simple est de recréer le wrapper temporaire ou de le stocker.
            // Pour l'efficacité, reconstruisons le wrapper (c'est rapide, juste des cos/sin).
            
            let poly = self.config.forest[self.outer_idx].get_polygon();
            let wrapper = TreeWrapper::new(self.outer_idx, poly);

            // On cherche dans le RTree stocké dans config
            let candidates: Vec<&TreeWrapper> = self.config.rtree
                .locate_in_envelope(&wrapper.envelope)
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
                    let current_poly = self.config.forest[self.outer_idx].get_polygon();
                    
                    if current_poly.intersects(&candidate.polygon) {
                        return Some((self.outer_idx, candidate.index));
                    }
                }
                continue;
            }

            // 2. Passer à l'arbre suivant
            self.outer_idx += 1;
            if self.outer_idx >= self.config.forest.len() {
                return None; // Terminé
            }
            
            // Recharger les candidats pour le nouvel arbre
            self.load_candidates();
        }
    }
}

// --- RESTE DU CODE (Submission, etc.) ---
pub struct Submission(Vec<Configuration>);
// ... (Le reste de votre code Submission reste identique)
