use grid::Grid;

pub trait TilePaperGrid<T> {
    fn get_wrapped(
        &self,
        row: impl TryInto<isize>,
        col: impl TryInto<isize>,
    ) -> &T;

    fn get_neighbours(
        &self,
        row: impl TryInto<usize>,
        col: impl TryInto<usize>,
    ) -> (
        Option<(usize, usize)>,
        Option<(usize, usize)>,
        Option<(usize, usize)>,
        Option<(usize, usize)>,
    );
}

impl<T> TilePaperGrid<T> for Grid<T> {
    fn get_wrapped(
        &self,
        row: impl TryInto<isize>,
        col: impl TryInto<isize>,
    ) -> &T {
        let rows = self.rows() as isize;
        let cols = self.cols() as isize;

        let r = row.try_into().unwrap_or(0);
        let c = col.try_into().unwrap_or(0);

        // Handle negative wrapping with rem_euclid
        let wrapped_r = r.rem_euclid(rows) as usize;
        let wrapped_c = c.rem_euclid(cols) as usize;

        &self[(wrapped_r, wrapped_c)]
    }

    fn get_neighbours(
        &self,
        row: impl TryInto<usize>,
        col: impl TryInto<usize>,
    ) -> (
        Option<(usize, usize)>,
        Option<(usize, usize)>,
        Option<(usize, usize)>,
        Option<(usize, usize)>,
    ) {
        let r = row.try_into().unwrap_or(0);
        let c = col.try_into().unwrap_or(0);

        let top = if r == 0 { None } else { Some((r - 1, c)) };
        let bottom = Some((r + 1, c));
        let left = if c == 0 { None } else { Some((r, c - 1)) };
        let right = Some((r, c + 1));

        (top, right, bottom, left)
    }
}
