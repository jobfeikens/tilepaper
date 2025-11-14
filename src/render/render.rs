use crate::render::texture::Texture;
use grid::Grid;
use image::{ImageBuffer, Pixel, imageops};
use std::ops::Deref;

pub fn render_grid<T, P, Container>(
    grid: Grid<Option<T>>,
) -> ImageBuffer<P, Vec<<P>::Subpixel>>
where
    T: Texture<P, Container>,
    P: Pixel,
    Container: Deref<Target = [P::Subpixel]>  ,
{
    let mut buffer = ImageBuffer::new(
        grid.cols() as u32 * T::width(),
        grid.rows() as u32 * T::height(),
    );

    for row in 0..grid.rows() {
        for col in 0..grid.cols() {
            let texture = match grid.get(row, col).unwrap() {
                Some(texture) => texture.render(),
                None => &T::render_invalid(),
            };

            assert_eq!(texture.width(), T::width());
            assert_eq!(texture.height(), T::height());

            imageops::overlay(
                &mut buffer,
                texture,
                col as i64 * T::width() as i64, // x-coordinate
                row as i64 * T::height() as i64, // y-coordinate
            );
        }
    }

    buffer
}
