use super::christmas_tree::{ChristmasTree, TreeWrapper};
use super::collision::CollisionIterator;
use rstar::{RTree, RTreeObject};
use std::f64::INFINITY;

// --- CONFIGURATION PRINCIPALE ---

#[derive(Clone)]
pub struct Configuration {
    pub forest: Vec<ChristmasTree>,
    pub wrappers: Vec<TreeWrapper>,
    pub(crate) rtree: RTree<TreeWrapper>,
    pub is_valid: Option<bool>,
}

impl Configuration {
    pub fn pre_allocate(nb_trees: usize) -> Self {
        let wrappers: Vec<TreeWrapper> = vec![TreeWrapper::default(); nb_trees];
        let rtree = RTree::bulk_load(wrappers.clone());
        Self {
            forest: vec![ChristmasTree::default(); nb_trees],
            wrappers,
            rtree,
            is_valid: None,
        }
    }

    pub fn new(forest: Vec<ChristmasTree>) -> Self {
        let wrappers: Vec<TreeWrapper> = forest
            .iter()
            .enumerate()
            .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
            .collect();

        let rtree = RTree::bulk_load(wrappers.clone());

        Self {
            forest,
            wrappers,
            rtree,
            is_valid: None,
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
        self.is_valid = None;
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

    pub fn check_from(&mut self, idx: usize) -> bool {
        let is_valid = !self.collisions().has_collision_with(idx);
        self.is_valid = Some(is_valid);
        is_valid
    }

    pub fn check(&mut self) -> bool {
        let is_valid = self.collisions().next().is_none();
        self.is_valid = Some(is_valid);
        is_valid
    }

    // Crée un nouvel itérateur basé sur l'état actuel de la configuration
    pub fn collisions(&self) -> CollisionIterator<'_> {
        CollisionIterator::new(self, 0)
    }

    pub fn score(&mut self) -> f64 {
        match self.is_valid {
            Some(true) => {
                let area = self.square_bounding_box_area();
                area / self.forest.len() as f64
            }
            None => match self.check() {
                true => {
                    let area = self.square_bounding_box_area();
                    area / self.forest.len() as f64
                }
                false => INFINITY,
            },
            Some(false) => INFINITY,
        }
    }
}
