use image::{DynamicImage, ImageReader};
use std::io;
use std::rc::Rc;
use crate::generate::level::HashedImage;
use crate::render::TextureMapper;

pub struct TestMapper2 {
}

impl TextureMapper<Rc<HashedImage>> for TestMapper2 {
    const WIDTH: u32 = 16;
    const HEIGHT: u32 = 16;

    fn map(&self, texture: &Rc<HashedImage>) -> DynamicImage {
        DynamicImage::ImageRgba8(texture.image.clone())
    }
}
