use super::christmas_tree::{ChristmasTree, TreeWrapper};
use super::collision::CollisionIterator;
use geo::Intersects;
use rstar::{RTree, RTreeObject};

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
        let forest = Vec::with_capacity(nb_trees);
        let wrappers = Vec::with_capacity(nb_trees);
        let rtree = RTree::new();
        Self {
            forest,
            wrappers,
            rtree,
            is_valid: Some(false),
        }
    }

    pub fn clear(&mut self) {
        self.forest.clear();
        self.wrappers.clear();
        self.rtree = RTree::new();
        self.is_valid = Some(false);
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

    /// Ajoute un nouvel arbre à la configuration et met à jour le R-Tree.
    pub fn add_tree(&mut self, tree: ChristmasTree) {
        let index = self.forest.len();
        self.forest.push(tree);

        let new_poly = self.forest[index].get_polygon();
        let new_wrapper = TreeWrapper::new(index, new_poly);
        self.wrappers.push(new_wrapper.clone());
        self.rtree.insert(new_wrapper);
        self.is_valid = None;
    }

    /// Reconstruit le R-Tree à partir de la forêt actuelle.
    /// Utile après des modifications en lot (comme Squeeze).
    pub fn rebuild_rtree(&mut self) {
        self.wrappers = self
            .forest
            .iter()
            .enumerate()
            .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
            .collect();
        self.rtree = RTree::bulk_load(self.wrappers.clone());
        self.is_valid = None;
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

    pub fn bounding_box_dimensions(&self) -> (f64, f64) {
        let (min_x, min_y, max_x, max_y) = self.bounding_box();
        (max_x - min_x, max_y - min_y)
    }

    /// Checks if the configuration is valid from a specific tree.
    /// If the configuration is already checked, returns the cached result.
    /// Otherwise, checks the configuration, however because we only check for one tree,
    /// we don't cache the result as we cannot be sure that the configuration is valid.
    ///
    /// Args:
    ///     idx: The index of the tree to check.
    ///
    /// Returns:
    ///     bool: True if the configuration is valid from the tree, False otherwise.
    pub fn check_from(&self, idx: usize) -> bool {
        match self.is_valid {
            Some(true) => return true,
            Some(false) => return false,
            None => {}
        }
        !self.collisions().has_collision_with(idx)
    }

    /// Checks if the configuration is valid.
    /// If the configuration is already checked, returns the cached result.
    /// Otherwise, checks the configuration and caches the result.
    ///
    /// Args:
    ///     None
    ///
    /// Returns:
    ///     bool: True if the configuration is valid, False otherwise.
    pub fn check(&mut self) -> bool {
        match self.is_valid {
            Some(true) => return true,
            Some(false) => return false,
            None => {}
        }
        let is_valid = self.collisions().next().is_none();
        self.is_valid = Some(is_valid);
        is_valid
    }

    // Crée un nouvel itérateur basé sur l'état actuel de la configuration
    pub fn collisions(&self) -> CollisionIterator<'_> {
        CollisionIterator::new(self, 0)
    }

    /// Checks if a list of trees has any collision with the current configuration.
    /// Does NOT add the trees to the configuration.
    ///
    /// Args:
    ///     trees: The list of trees to check.
    ///
    /// Returns:
    ///     bool: True if the configuration is valid with the trees, False otherwise.
    pub fn check_collision_with_trees(&self, trees: &[ChristmasTree]) -> bool {
        for tree in trees {
            let wrapper = TreeWrapper::new(0, tree.get_polygon()); // index 0 is check-only

            // Check against RTree
            // We can use locate_in_envelope_intersecting or similar
            // But we need exact intersection check

            let envelope = wrapper.envelope();
            let candidates = self.rtree.locate_in_envelope_intersecting(&envelope);

            for candidate in candidates {
                // Exact check
                if wrapper.polygon.intersects(&candidate.polygon) {
                    return true;
                }
            }
        }
        false
    }
}
