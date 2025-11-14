use std::rc::Rc;
use grid::Grid;
use crate::matrix::Matrix;
use crate::tile::Tile;

pub fn tiles_from_tilesheet(tilesheet: &Grid<u8>) -> Vec<Rc<Tile<u8>>> {
    let mut tiles: Vec<Tile<u8>> = tilesheet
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

    let tile_refs: Vec<Rc<Tile<u8>>> = tiles.into_iter().map(Rc::new).collect();

    for tile_rc in &tile_refs {
        tile_rc.calculate_adjacencies(&tile_refs);
    }

    tile_refs
}