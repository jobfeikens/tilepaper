use crate::tile::{Tile};
use rand::{
    distr::{Distribution, weighted::WeightedIndex},
    rngs::StdRng,
};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Cell<T> {
    pub entropy: usize,
    pub tile: Option<Rc<Tile<T>>>,
    pub possibilities: Vec<Rc<Tile<T>>>,
    pub invalid: bool,
}

impl<T> Cell<T> {
    pub fn init(entropy: usize, possibilities: Vec<Tile<T>>) -> Self where T: PartialEq {
        let tile_refs = possibilities.into_iter().map(Rc::new).collect::<Vec<_>>();
        
        for tile_rc in &tile_refs {
            tile_rc.calculate_adjacencies(&tile_refs);
        }
        
        Self {
            tile: None,
            possibilities: tile_refs,
            entropy,
            invalid: false,
        }
    }

    pub fn collapse_random(&mut self, rng: &mut StdRng) -> Option<Rc<Tile<T>>> {
        if self.possibilities.is_empty() {
            self.invalid = true;
            return None;
        }

        let dist = WeightedIndex::new(
            self.possibilities.iter().map(|tile| tile.frequency),
        )
        .unwrap();

        let tile = self.possibilities[dist.sample(rng)].clone();
        self.tile = Some(tile.clone());

        Some(tile)
    }

    pub fn collapse(&mut self) {
        self.tile = Some(self.possibilities[0].clone());
    }

    pub fn reduce(&mut self, valid_tiles: Vec<Rc<Tile<T>>>) {
        // Keep only tiles that are both in current possibilities AND in valid_tiles
        self.possibilities.retain(|tile| {
            valid_tiles.iter().any(|valid| Rc::ptr_eq(tile, valid))
        });

        // if self.possibilities.len() == 1 {
        //     self.collapse();
        // }

        // Recalculate entropy based on remaining possibilities
        self.entropy =
            self.possibilities.iter().map(|tile| tile.frequency).sum();

        if self.entropy == 0 {
            self.entropy = 9001;
        }
    }
}
