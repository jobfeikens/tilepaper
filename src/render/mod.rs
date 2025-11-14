pub mod debug;
pub mod render;
pub mod test_mapper;
pub mod test_mapper2;
pub mod texture;

pub use render::render_grid;

use image::DynamicImage;

/// Map a tile to a texture
pub trait TextureMapper<T> {
    const WIDTH: u32;
    const HEIGHT: u32;

    fn map(&self, tile: &T) -> DynamicImage;
}

/// Map a tile to a character
pub trait TextMapper<T> {
    fn map(&self, tile: &T) -> &DynamicImage;
}
