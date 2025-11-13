use crate::invalid::InvalidValue;
use crate::matrix::Matrix;
use grid::Grid;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Deref;
use std::{
    cell::RefCell,
    io::{self, Write},
    rc::Rc,
};

#[derive(Clone, Debug)]
pub struct Tile<T> {
    pub matrix: Matrix<T>,
    pub texture: T,
    pub frequency: usize,
    pub adjacencies: RefCell<Adjacencies<T>>,
}

#[derive(Clone)]
pub struct Adjacencies<T> {
    pub top: Vec<Rc<Tile<T>>>,
    pub right: Vec<Rc<Tile<T>>>,
    pub bottom: Vec<Rc<Tile<T>>>,
    pub left: Vec<Rc<Tile<T>>>,
}

impl<T> Tile<T> {
    pub fn new(matrix: Matrix<T>, texture: T) -> Self {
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

    pub fn calculate_adjacencies(&self, tiles: &[Rc<Tile<T>>])
    where
        T: PartialEq,
    {
        let mut adj = self.adjacencies.borrow_mut();

        for tile in tiles {
            if self.matrix.top() == tile.matrix.bottom() {
                adj.top.push(tile.clone());
            }
            if self.matrix.right() == tile.matrix.left() {
                adj.right.push(tile.clone());
            }
            if self.matrix.bottom() == tile.matrix.top() {
                adj.bottom.push(tile.clone());
            }
            if self.matrix.left() == tile.matrix.right() {
                adj.left.push(tile.clone());
            }
        }
    }
}

pub fn tiles_from_tilesheet<T>(tilesheet: &Grid<T>) -> Vec<Rc<Tile<T>>>
where
    T: Clone + PartialEq + Ord,
{
    let mut tiles: Vec<Tile<T>> = tilesheet
        .indexed_iter()
        // Create 3x3 grid of connections for each tile
        .map(|((row, col), _)| {
            let matrix = Matrix::new_wrapped(tilesheet, row, col);
            let center = matrix.center().clone();
            Tile::new(matrix, center)
        })
        .collect();

    // Step 2: Sort by matrix to group duplicates
    tiles.sort_by(|a, b| a.matrix.cmp(&b.matrix));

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

    let tile_refs: Vec<Rc<Tile<T>>> = tiles.into_iter().map(Rc::new).collect();

    for tile_rc in &tile_refs {
        tile_rc.calculate_adjacencies(&tile_refs);
    }

    tile_refs
}

pub fn invalid_tile<T>() -> Tile<T>
where
    T: InvalidValue,
{
    Tile {
        frequency: 0,
        texture: T::INVALID,
        matrix: Matrix::new_from_array([
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
            T::INVALID,
        ]),
        adjacencies: RefCell::new(Adjacencies::default()),
    }
}

#[allow(dead_code)]
pub fn pretty_tiles<T>(tiles: &Vec<Tile<T>>)
where
    T: Deref + Display,
{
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
                print!(
                    "{} {} {}{}",
                    matrix.at(row, 0),
                    matrix.at(row, 1),
                    matrix.at(row, 2),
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

impl<T> Default for Adjacencies<T> {
    fn default() -> Self {
        Self {
            top: Vec::new(),
            right: Vec::new(),
            bottom: Vec::new(),
            left: Vec::new(),
        }
    }
}

// Custom Debug implementation for Adjacencies because adjacencies in Tile can refer to itself,
// causing an infinite loop
impl<T> Debug for Adjacencies<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Adjacencies")
            .field("top", &self.top.len())
            .field("right", &self.right.len())
            .field("bottom", &self.bottom.len())
            .field("left", &self.left.len())
            .finish()
    }
}
