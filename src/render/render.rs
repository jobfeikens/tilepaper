use grid::Grid;
use image::{ImageBuffer, Rgba, imageops};
use crate::render::Texture;

pub fn render_grid<T>(grid: Grid<T>) -> ImageBuffer<Rgba<u8>, Vec<u8>>
where
    T: Texture,
{
    let mut buffer = ImageBuffer::new(
        grid.cols() as u32 * T::WIDTH,
        grid.rows() as u32 * T::HEIGHT,
    );

    for row in 0..grid.rows() {
        for col in 0..grid.cols() {
            let pixels = grid.get(row, col).unwrap().as_pixels();
            assert_eq!(pixels.width(), T::WIDTH);
            assert_eq!(pixels.height(), T::HEIGHT);

            imageops::overlay(
                &mut buffer,
                pixels,
                col as i64 * T::WIDTH as i64,  // x-coordinate
                row as i64 * T::HEIGHT as i64, // y-coordinate
            );
        }
    }

    buffer
}
