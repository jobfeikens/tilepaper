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
    pub fn new(matrix: Matrix<T>) -> Self {
        Tile {
            matrix,
            frequency: 1,
            adjacencies: Default::default(),
        }
    }

    pub fn new2(matrix: Matrix<T>, frequency: usize) -> Self {
        Tile {
            matrix,
            frequency,
            adjacencies: Default::default(),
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
// 
// pub fn invalid_tile<T>() -> Tile<T>
// where
//     T: InvalidValue,
// {
//     Tile {
//         frequency: 0,
//         matrix: Matrix::new_from_array([
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//             T::invalid(),
//         ]),
//         adjacencies: RefCell::new(Adjacencies::default()),
//     }
// }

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
