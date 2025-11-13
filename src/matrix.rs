use crate::tilegrid::TilePaperGrid;
use std::fmt::{Debug, Formatter};

// 3x3 matrix
#[derive(Copy, Clone, Hash, PartialEq, Eq, Ord, PartialOrd)]
pub struct Matrix<T>([T; 9]);

impl<T> Matrix<T> {
    pub fn new_from_array(connections: [T; 9]) -> Self {
        Self(connections)
    }

    pub fn new_wrapped(
        grid: &impl TilePaperGrid<T>,
        row: usize,
        col: usize,
    ) -> Self
    where
        T: Clone,
    {
        Self::new_from_array([
            grid.get_wrapped(row, col).clone(),
            grid.get_wrapped(row, col + 1).clone(),
            grid.get_wrapped(row, col + 2).clone(),
            grid.get_wrapped(row + 1, col).clone(),
            grid.get_wrapped(row + 1, col + 1).clone(),
            grid.get_wrapped(row + 1, col + 2).clone(),
            grid.get_wrapped(row + 2, col).clone(),
            grid.get_wrapped(row + 2, col + 1).clone(),
            grid.get_wrapped(row + 2, col + 2).clone(),
        ])
    }

    pub fn top(&self) -> [&T; 6] {
        #[rustfmt::skip]
        return [
            &self.0[0], &self.0[1], &self.0[2],
            &self.0[3], &self.0[4], &self.0[5],
            //elf.0[6], &self.0[7], &self.0[8],
        ];
    }
    pub fn right(&self) -> [&T; 6] {
        #[rustfmt::skip]
        return [
           /*self.0[0]*/&self.0[1], &self.0[2],
           /*self.0[3]*/&self.0[4], &self.0[5],
           /*self.0[6]*/&self.0[7], &self.0[8],
        ];
    }
    pub fn bottom(&self) -> [&T; 6] {
        #[rustfmt::skip]
        return [
            //elf.0[0], &self.0[1], &self.0[2],
            &self.0[3], &self.0[4], &self.0[5],
            &self.0[6], &self.0[7], &self.0[8],
        ];
    }
    pub fn left(&self) -> [&T; 6] {
        #[rustfmt::skip]
        return [
            &self.0[0], &self.0[1],//self.0[2],
            &self.0[3], &self.0[4],//self.0[5],
            &self.0[6], &self.0[7],//self.0[8],
        ];
    }

    pub fn at(&self, row: usize, col: usize) -> &T {
        assert!(row < 3 && col < 3);
        &self.0[row * 3 + col]
    }
    
    pub fn center(&self) -> &T {
        &self.0[4]
    }
}

impl<T> Debug for Matrix<T> where T: Debug {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Matrix {{")?;
        writeln!(f, "    {:?}, {:?}, {:?},", self.0[0], self.0[1], self.0[2])?;
        writeln!(f, "    {:?}, {:?}, {:?},", self.0[3], self.0[4], self.0[5])?;
        writeln!(f, "    {:?}, {:?}, {:?},", self.0[6], self.0[7], self.0[8])?;
        write!(f, "}}")?;
        Ok(())
    }
}
