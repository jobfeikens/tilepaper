use grid::Grid;
use rand::rngs::StdRng;
use std::fmt::Debug;
use std::{
    rc::Rc,
};

use crate::invalid::InvalidValue;
use crate::{cell::Cell, tile::Tile};
use crate::render::debug::render_stdout;

#[derive(Clone, Debug)]
pub struct Wfc<T> {
    rng: StdRng,
    grid: Grid<Cell<T>>,
}

const DEPTH: usize = 2;


impl<T> Wfc<T> {
    pub fn init(width: usize, height: usize, cell: Cell<T>, rng: StdRng) -> Self
    where
        T: Clone,
    {
        Self {
            rng,
            grid: Grid::init(width, height, cell),
        }
    }

    /// Generates a new grid based on the current state of the wfc.
    pub fn generate(mut self) -> Grid<T>
    where
        T: Clone + InvalidValue,
    {
        while !self.is_finished() {
            self.generate_step()
        }

        // self.pretty_grid();
        self.grid.map(|cell| cell.tile.unwrap().texture.clone())
    }

    fn generate_step(&mut self) where T: InvalidValue {
        let Some((row, col)) = self.get_next_cell_pos() else {
            return;
        };

        let Some(cell) = self.grid.get_mut(row, col) else {
            return;
        };

        let Some(tile) = cell.collapse_random(&mut self.rng) else {
            return;
        };

        self.reduce_neighbours((row, col), Vec::from([tile]), 1);
    }

    fn is_finished(&self) -> bool {
        self.grid.iter().all(|cell| cell.tile.is_some())
    }

    fn get_next_cell_pos(&self) -> Option<(usize, usize)> {
        self.grid
            .indexed_iter()
            .filter(|(_pos, cell)| cell.tile.is_none())
            .map(|(pos, cell)| (cell.entropy, pos))
            .min_by_key(|(entropy, _pos)| *entropy)
            .map(|(_entropy, pos)| pos)
    }

    fn reduce_neighbours(
        &mut self,
        (row, col): (usize, usize),
        tiles: Vec<Rc<Tile<T>>>,
        depth: usize,
    ) {
        if depth > DEPTH {
            return;
        }

        // Top cell (check row > 0 before subtracting)
        if row > 0
            && let Some(tcell) = self.grid.get_mut(row - 1, col)
        {
            let mut adj = Vec::new();
            for tile in tiles.iter() {
                adj.extend(tile.adjacencies.borrow().top.clone());
            }

            tcell.reduce(adj.clone());

            self.reduce_neighbours((row - 1, col), adj, depth + 1);
        }

        // Right cell
        if let Some(rcell) = self.grid.get_mut(row, col + 1) {
            let mut adj = Vec::new();
            for tile in tiles.iter() {
                adj.extend(tile.adjacencies.borrow().right.clone());
            }

            rcell.reduce(adj.clone());

            self.reduce_neighbours((row, col + 1), adj, depth + 1);
        }

        // Bottom cell
        if let Some(bcell) = self.grid.get_mut(row + 1, col) {
            let mut adj = Vec::new();
            for tile in tiles.iter() {
                adj.extend(tile.adjacencies.borrow().bottom.clone());
            }

            bcell.reduce(adj.clone());

            self.reduce_neighbours((row + 1, col), adj, depth + 1);
        }

        // Left cell (check col > 0 before subtracting)
        if col > 0
            && let Some(lcell) = self.grid.get_mut(row, col - 1)
        {
            let mut adj = Vec::new();
            for tile in tiles.iter() {
                adj.extend(tile.adjacencies.borrow().left.clone());
            }

            lcell.reduce(adj.clone());

            self.reduce_neighbours((row, col - 1), adj, depth + 1);
        }
    }

    // #[allow(dead_code)]
    // fn animate(&self) {
    //     self.pretty_grid();
    //     println!();
    //     io::stdout().flush().unwrap();
    //     sleep(std::time::Duration::from_millis(ANIMATION_DELAY));
    //     // clear debug output
    //     print!("\x1B[2J");
    // }
    //
    // #[allow(dead_code)]
    // fn pretty_grid(&self) {
    //     let width = self.grid.cols();
    //     for (i, cell) in self.grid.iter().enumerate() {
    //         match &cell.tile {
    //             Some(tile) => match tile.texture {
    //                 9 => print!("{:<2}", "--"),
    //                 1 => print!("{:<2}", "░░"),
    //                 2 => print!("{:<2}", "▒▒"),
    //                 3 => print!("{:<2}", "▓▓"),
    //                 4 => print!("{:<2}", "██"),
    //                 _ => print!("{:<2}", "??"),
    //             },
    //             None => {
    //                 if cell.entropy > 99 {
    //                     print!("{:<2}", "  ");
    //                 } else {
    //                     print!("{:<2}", cell.possibilities.len());
    //                 }
    //             }
    //         }
    //
    //         if (i + 1) % width == 0 {
    //             println!();
    //         }
    //
    //         io::stdout().flush().unwrap();
    //     }
    // }
}

impl Wfc<u8> {
    pub fn debug_generate(mut self) -> Grid<u8> {
        while !self.is_finished() {
            self.generate_step();
            render_stdout(&mut self.grid, true);
        }

        render_stdout(&mut self.grid, false);

        self.grid.map(|cell| cell.tile.unwrap().texture.clone())
    }
}

