use super::christmas_tree::{ChristmasTree, TreeWrapper};
use super::collision::CollisionIterator;
use super::geometry::polygons_intersect;
use rstar::{RTree, RTreeObject};
use std::fmt;

// --- CONFIGURATION PRINCIPALE ---

#[derive(Clone)]
pub struct Configuration {
    pub forest: Vec<ChristmasTree>,
    pub wrappers: Vec<TreeWrapper>,
    pub rtree: RTree<TreeWrapper>,
}

impl fmt::Display for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, tree) in self.forest.iter().enumerate() {
            write!(f, "Tree at index {}: {} \n", index, tree)?;
        }
        Ok(())
    }
}

impl Configuration {
    pub fn pre_allocate(nb_trees: usize) -> Self {
        let forest = Vec::with_capacity(nb_trees);
        let wrappers = Vec::with_capacity(nb_trees);
        let rtree = RTree::new();
        Self {
            forest,
            wrappers,
            rtree,
        }
    }

    pub fn clear(&mut self) {
        self.forest.clear();
        self.wrappers.clear();
        self.rtree = RTree::new();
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
        }
    }

    pub fn bonding_box_touching_trees(&self, on_x: bool, on_right: bool) -> impl Iterator<Item=usize> {

        let (min_x, min_y, max_x, max_y) = self.bounding_box();

        self.rtree.iter()
            .filter(move |tree_wrapper| {
                let envelope = tree_wrapper.envelope();
                if on_x {
                    if on_right {
                        envelope.upper()[0] >= max_x
                    } else {
                        envelope.lower()[0] <= min_x
                    }
                } else {
                    if on_right {
                        envelope.upper()[1] >= max_y
                    } else {
                        envelope.lower()[1] <= min_y
                    }
                }
            })
            .map(|tree_wrapper| tree_wrapper.index)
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

    /// Ajoute un nouvel arbre à la configuration et met à jour le R-Tree.
    /// Cette opération est moins efficace que de tout reconstruire si on ajoute beaucoup d'arbres.
    pub fn add_tree(&mut self, tree: ChristmasTree) {
        let index = self.forest.len();
        self.forest.push(tree);

        let new_poly = self.forest[index].get_polygon();
        let new_wrapper = TreeWrapper::new(index, new_poly);
        self.wrappers.push(new_wrapper.clone());
        self.rtree.insert(new_wrapper);
    }

    /// Reconstructs the R-Tree from the current forest.
    /// Useful after batch modifications (like Squeeze).
    /// It is better than inserting one by one because it is more efficient.
    /// 
    pub fn rebuild_rtree(&mut self) {
        self.wrappers = self
            .forest
            .iter()
            .enumerate()
            .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
            .collect();
        self.rtree = RTree::bulk_load(self.wrappers.clone());
    }

    /// Returns the bounding box of the configuration.
    ///
    /// Returns:
    ///     (f64, f64, f64, f64): (min_x, min_y, max_x, max_y).
    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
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
            (0.0, 0.0, 0.0, 0.0)
        } else {
            (min_x, min_y, max_x, max_y)
        }
    }

    /// Returns the dimensions of the bounding box of the configuration.
    /// 
    /// # Returns:
    ///     (f64, f64): (width, height).
    pub fn bounding_box_dimensions(&self) -> (f64, f64) {
        let (min_x, min_y, max_x, max_y) = self.bounding_box();
        (max_x - min_x, max_y - min_y)
    }

    pub fn has_collision_with(&self, idx: usize) -> bool {
        self.get_collision_iterator().has_collision_with(idx)
    }

    /// Checks if the configuration has any collision.
    ///
    /// Returns:
    ///     bool: True if there is a collision, False otherwise.
    pub fn has_any_collision(&self) -> bool {
        self.get_collision_iterator().has_any_collision()
    }

    pub fn get_collision_iterator(& self) -> CollisionIterator<'_> {
        CollisionIterator::new(&self)
    }

    pub fn has_collision_with_trees(&self, trees: &[ChristmasTree]) -> bool {
        for tree in trees.iter() {
            let wrapper = TreeWrapper::new(0, tree.get_polygon()); // index 0 is check-only


            // Check against RTree
            // We can use locate_in_envelope_intersecting or similar
            // But we need exact intersection check

            let envelope = wrapper.envelope();
            let candidates = self.rtree.locate_in_envelope_intersecting(&envelope);

            for candidate in candidates {
                // Exact check
                if polygons_intersect(&wrapper.polygon, &candidate.polygon) {

                    return true;
                }
            }
        }
        false
    }
}
