use super::christmas_tree::TreeWrapper;
use super::configuration::Configuration;
use coarse_prof::profile;
use geo::Intersects;
use rstar::RTreeObject;

// --- ITERATEUR DE COLLISIONS ---

pub struct CollisionIterator<'a> {
    config: &'a Configuration,
    outer_idx: usize,
    inner_candidates: std::vec::IntoIter<&'a TreeWrapper>,
}

impl<'a> CollisionIterator<'a> {
    pub fn new(config: &'a Configuration, idx: usize) -> Self {
        let mut it = CollisionIterator {
            config,
            outer_idx: idx,
            inner_candidates: Vec::new().into_iter(),
        };
        it.load_candidates();
        it
    }

    pub fn load_candidates(&mut self) {
        if self.outer_idx < self.config.forest.len() {
            let wrapper = &self.config.wrappers[self.outer_idx];
            let envelope = wrapper.envelope();

            // On cherche dans le RTree stocké dans config
            let candidates: Vec<&TreeWrapper> = {
                profile!("RTree::query");
                self.config
                    .rtree
                    .locate_in_envelope_intersecting(&envelope)
                    .collect()
            };

            self.inner_candidates = candidates.into_iter();
        }
    }

    pub fn has_collision_with(&mut self, idx: usize) -> bool {
        self.outer_idx = idx;
        self.load_candidates();

        while let Some(candidate) = self.inner_candidates.next() {
            // Pour un check local, on doit vérifier TOUS les voisins, sauf soi-même
            if candidate.index != self.outer_idx {
                let current_poly = &self.config.wrappers[self.outer_idx].polygon;

                let intersects = {
                    profile!("Polygon::intersects");
                    current_poly.intersects(&candidate.polygon)
                };

                if intersects {
                    return true;
                }
            }
        }
        false
    }
}

impl<'a> Iterator for CollisionIterator<'a> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        while self.outer_idx < self.config.forest.len() {
            // 1. Essayer le prochain candidat pour l'arbre courant
            while let Some(candidate) = self.inner_candidates.next() {
                // Pour l'itérateur global, on ne vérifie que si l'index est supérieur
                // pour éviter les doublons A-B et B-A
                if candidate.index > self.outer_idx {
                    let current_poly = &self.config.wrappers[self.outer_idx].polygon;

                    let intersects = {
                        profile!("Polygon::intersects");
                        current_poly.intersects(&candidate.polygon)
                    };

                    if intersects {
                        return Some((self.outer_idx, candidate.index));
                    }
                }
            }

            // 2. Passer à l'arbre suivant
            self.outer_idx += 1;
            // Recharger les candidats pour le nouvel arbre
            self.load_candidates();
        }
        None
    }
}
