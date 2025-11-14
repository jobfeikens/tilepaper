use image::{DynamicImage, ImageReader};
use std::io;
use crate::render::TextureMapper;

pub struct TestMapper {
    texture1: DynamicImage,
    texture2: DynamicImage,
    texture3: DynamicImage,
    texture4: DynamicImage,
    invalid: DynamicImage,
    unknown: DynamicImage,
}

impl TestMapper {
    pub fn load() -> io::Result<Self> {
        let this = TestMapper {
            texture1: load("1")?,
            texture2: load("2")?,
            texture3: load("3")?,
            texture4: load("4")?,
            invalid: load("invalid")?,
            unknown: load("unknown")?,
        };
        Ok(this)
    }
}

impl TextureMapper<u8> for TestMapper {
    const WIDTH: u32 = 8;
    const HEIGHT: u32 = 8;

    fn map(&self, texture: &u8) -> DynamicImage {
        match *texture {
            1 => self.texture1.clone(),
            2 => self.texture2.clone(),
            3 => self.texture3.clone(),
            4 => self.texture4.clone(),
            9 => self.invalid.clone(),
            _ => self.unknown.clone(),
        }
    }
}

fn load(name: &str) -> io::Result<DynamicImage> {
    let x = ImageReader::open(format!("textures/{}.png", name))?
        .decode()
        .unwrap();
    Ok(x)
}
