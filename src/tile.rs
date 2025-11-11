use crate::matrix::Matrix;
use grid::Grid;
use std::{
    cell::RefCell,
    io::{self, Write},
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjacencies {
    pub top: Vec<Rc<Tile>>,
    pub right: Vec<Rc<Tile>>,
    pub bottom: Vec<Rc<Tile>>,
    pub left: Vec<Rc<Tile>>,
}

impl Default for Adjacencies {
    fn default() -> Self {
        Self {
            top: Vec::new(),
            right: Vec::new(),
            bottom: Vec::new(),
            left: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    pub matrix: Matrix<u8>,
    pub texture: u8,
    pub frequency: u16,
    pub adjacencies: RefCell<Adjacencies>,
}

impl Tile {
    pub fn new(matrix: Matrix<u8>, texture: u8) -> Self {
        Self {
            matrix,
            texture,
            frequency: 1,
            adjacencies: RefCell::new(Adjacencies::default()),
        }
    }

    pub fn increment_frequency(&mut self) {
        self.frequency += 1;
    }

    pub fn calculate_adjacencies(&self, tiles: &[Rc<Tile>]) {
        let mut adj = self.adjacencies.borrow_mut();

        for tile_rc in tiles {
            let tile = &**tile_rc;

            if self.matrix.top() == tile.matrix.bottom() {
                adj.top.push(tile_rc.clone());
            }
            if self.matrix.right() == tile.matrix.left() {
                adj.right.push(tile_rc.clone());
            }
            if self.matrix.bottom() == tile.matrix.top() {
                adj.bottom.push(tile_rc.clone());
            }
            if self.matrix.left() == tile.matrix.right() {
                adj.left.push(tile_rc.clone());
            }
        }
    }
}

pub fn tiles_from_tilesheet(tilesheet: &Grid<u8>) -> Vec<Rc<Tile>> {
    let mut tiles: Vec<Tile> = tilesheet
        .indexed_iter()
        // Create 3x3 grid of connections for each tile
        .map(|((row, col), _)| {
            let matrix = Matrix::new_wrapped(tilesheet, row, col);
            Tile::new(matrix, matrix.0[4])
        })
        .collect();

    // Step 2: Sort by matrix to group duplicates
    tiles.sort_by(|a, b| a.matrix.0.cmp(&b.matrix.0));

    // Deduplicate list of grid of connections,
    // increasing the frequency of each connection
    tiles.dedup_by(|tile1, tile2| {
        if tile1.matrix.eq(&tile2.matrix) {
            tile2.increment_frequency();
            true
        } else {
            false
        }
    });

    let tile_refs: Vec<Rc<Tile>> = tiles.into_iter().map(Rc::new).collect();

    for tile_rc in &tile_refs {
        tile_rc.calculate_adjacencies(&tile_refs);
    }

    tile_refs
}

pub fn invalid_tile(value: u8) -> Tile {
    Tile {
        frequency: 0,
        texture: value,
        matrix: Matrix::new_from_array([
            value, value, value, value, value, value, value, value, value,
        ]),
        adjacencies: RefCell::new(Adjacencies::default()),
    }
}

#[allow(dead_code)]
pub fn pretty_tiles(tiles: &Vec<Tile>) {
    let matrices_per_line = 12;
    let padding = "   ";

    for chunk in tiles.chunks(matrices_per_line) {
        // ---- Print frequencies ----
        for tile in chunk {
            print!("{:^5}{}", tile.frequency, padding);
        }
        println!();

        // ---- Print 3×3 matrices ----
        for row in 0..3 {
            for tile in chunk {
                let matrix = &tile.matrix;
                let start = row * 3;
                print!(
                    "{} {} {}{}",
                    matrix.0[start],
                    matrix.0[start + 1],
                    matrix.0[start + 2],
                    padding
                );
            }
            println!();
        }

        println!();

        // ---- Force flush output for immediate visibility ----
        io::stdout().flush().unwrap();
    }
}
