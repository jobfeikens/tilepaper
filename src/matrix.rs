use crate::tilegrid::TilePaperGrid;

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub struct Matrix<T>(pub [T; 9])
where
    T: Clone;

impl<T> Matrix<T>
where
    T: Clone,
{
    pub fn new_from_array(connections: [T; 9]) -> Self {
        Self(connections)
    }

    pub fn new_wrapped(
        grid: &impl TilePaperGrid<T>,
        row: usize,
        col: usize,
    ) -> Self {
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
}
