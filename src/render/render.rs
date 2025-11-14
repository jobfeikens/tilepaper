use grid::Grid;
use image::{ImageBuffer, Rgba, imageops};
use crate::render::TextureMapper;

pub fn render_grid<T, M>(grid: Grid<T>, mapper: &M) -> ImageBuffer<Rgba<u8>, Vec<u8>>
where
    M: TextureMapper<T>
{
    let mut buffer = ImageBuffer::new(
        grid.cols() as u32 * M::WIDTH,
        grid.rows() as u32 * M::HEIGHT,
    );

    for row in 0..grid.rows() {
        for col in 0..grid.cols() {
            let pixels = mapper.map(grid.get(row, col).unwrap());

            assert_eq!(pixels.width(), M::WIDTH);
            assert_eq!(pixels.height(), M::HEIGHT);

            imageops::overlay(
                &mut buffer,
                &pixels,
                col as i64 * M::WIDTH as i64,  // x-coordinate
                row as i64 * M::HEIGHT as i64, // y-coordinate
            );
        }
    }

    buffer
}
