use image::{DynamicImage, ImageBuffer, Pixel};

pub trait Texture<P, Container> {
    fn width() -> u32;
    fn height() -> u32;

    fn render(&self) -> &ImageBuffer<P, Container>
    where
        P: Pixel;

    fn render_invalid() -> ImageBuffer<P, Container>
    where
        P: Pixel;
}
