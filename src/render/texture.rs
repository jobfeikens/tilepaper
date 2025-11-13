use image::{DynamicImage};

pub trait Texture {
    const WIDTH: u32;
    const HEIGHT: u32;
    
    fn as_pixels(&self) -> &DynamicImage;
}
