use crate::tile::{Adjacencies, Tile};
use rand::{
    distr::{Distribution, weighted::WeightedIndex},
    random,
    rngs::StdRng,
};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Debug)]
pub struct Cell {
    pub invlid_tile: Rc<Tile>,
    pub entropy: usize,
    pub tile: Option<Rc<Tile>>,
    pub possiblilities: Vec<Rc<Tile>>,
}

impl Cell {
    pub fn new(
        entropy: usize,
        possiblilities: Vec<Rc<Tile>>,
        invlid_tile: Rc<Tile>,
    ) -> Self {
        Self {
            invlid_tile,
            tile: None,
            possiblilities,
            entropy,
        }
    }

    pub fn collapse_random(&mut self, rng: &mut StdRng) -> Option<Rc<Tile>> {
        if self.possiblilities.is_empty() {
            self.tile = Some(self.invlid_tile.clone());
            return None;
        }

        let dist = WeightedIndex::new(
            self.possiblilities.iter().map(|tile| tile.frequency),
        )
        .unwrap();

        let tile = self.possiblilities[dist.sample(rng)].clone();
        self.tile = Some(tile.clone());

        Some(tile)
    }

    pub fn collapse(&mut self) {
        self.tile = Some(self.possiblilities[0].clone());
    }

    pub fn reduce(&mut self, valid_tiles: Vec<Rc<Tile>>) {
        // Keep only tiles that are both in current possibilities AND in valid_tiles
        self.possiblilities.retain(|tile| {
            valid_tiles.iter().any(|valid| Rc::ptr_eq(tile, valid))
        });

        // if self.possiblilities.len() == 1 {
        //     self.collapse();
        // }

        // Recalculate entropy based on remaining possibilities
        self.entropy = self
            .possiblilities
            .iter()
            .map(|tile| tile.frequency)
            .sum::<u16>() as usize;

        if self.entropy == 0 {
            self.entropy = 9001;
        }
    }
}
