use super::christmas_tree::TreeWrapper;
use super::configuration::Configuration;
use super::geometry::polygons_intersect;
use rstar::RTreeObject;

// --- ITERATEUR DE COLLISIONS ---

#[derive(Clone)]
pub struct CollisionIterator<'a> {
    config: &'a Configuration,
    inner_candidates: std::vec::IntoIter<&'a TreeWrapper>,
}

impl<'a> CollisionIterator<'a> {
    pub fn new(config: &'a Configuration) -> Self {
        CollisionIterator {
            config,
            inner_candidates: Vec::new().into_iter(),
        }
    }

    /// Charges the candidates which may collide with the tree at index `idx`.
    /// 
    /// ### Arguments
    /// * `idx` - Index of the outer tree to check collisions for.
    /// 
    /// ### Effects
    /// * Updates `self.inner_candidates` with the new candidates.
    /// * Panics if `idx` is out of bounds.
    pub fn load_candidates(&mut self, idx: usize) {
        if idx < self.config.forest.len() {
            let wrapper = &self.config.wrappers[idx];
            let envelope = wrapper.envelope();

            // On cherche dans le RTree stocké dans config
            let candidates: Vec<&TreeWrapper> = {
                self.config
                    .rtree
                    .locate_in_envelope_intersecting(&envelope)
                    .collect()
            };

            self.inner_candidates = candidates.into_iter();
        }
        else {
            panic!("Outer index out of bounds in CollisionIterator");
        }
    }

    pub fn has_collision_with(&mut self, idx: usize) -> bool {
        self.load_candidates(idx);

        let poly = &self.config.wrappers[idx].polygon;

        while let Some(candidate) = self.inner_candidates.next() {
            if candidate.index != idx {
                let intersects = polygons_intersect(poly, &candidate.polygon);

                if intersects {
                    return true;
                }
            }
        }
        false
    }

    pub fn has_any_collision(&mut self) -> bool {
        for idx in 0..self.config.forest.len() {
                
            self.load_candidates(idx);

            let poly = &self.config.wrappers[idx].polygon;

            while let Some(candidate) = self.inner_candidates.next() {
                // Pour l'itérateur global, on ne vérifie que si l'index est supérieur
                // pour éviter les doublons A-B et B-A
                if candidate.index > idx {
                    let intersects = polygons_intersect(poly, &candidate.polygon);

                    if intersects {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Returns the next pair of indices of trees that are colliding.
    /// 
    /// ### Returns
    /// * `Option<(usize, usize)>` - Some((i, j)) if a collision is found between trees i and j, None otherwise.
    pub fn next_tree_collision(&mut self) -> Option<(usize, usize)> {
        for idx in 0..self.config.forest.len() {
            self.load_candidates(idx);
            let poly = &self.config.wrappers[idx].polygon;

            while let Some(candidate) = self.inner_candidates.next() {
                // Pour l'itérateur global, on ne vérifie que si l'index est supérieur
                // pour éviter les doublons A-B et B-A
                if candidate.index > idx {
                    let intersects = polygons_intersect(poly, &candidate.polygon);

                    if intersects {
                        return Some((idx, candidate.index));
                    }
                }
            }
        }
        None
    }
}