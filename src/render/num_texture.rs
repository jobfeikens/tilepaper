use image::{DynamicImage, ImageReader};
use lazy_static::lazy_static;
use crate::render::Texture;

impl Texture for u8 {
    const WIDTH: u32 = 8;
    const HEIGHT: u32 = 8;
    
    fn as_pixels(&self) -> &DynamicImage {
        match self {
            1 => &NUM_TEXTURE_1,
            2 => &NUM_TEXTURE_2,
            3 => &NUM_TEXTURE_3,
            4 => &NUM_TEXTURE_4,
            9 => &NUM_TEXTURE_INVALID,
            _ => &NUM_TEXTURE_UNKNOWN,
        }
    }
}

lazy_static! {
    static ref NUM_TEXTURE_1: DynamicImage = num_texture("1");
    static ref NUM_TEXTURE_2: DynamicImage = num_texture("2");
    static ref NUM_TEXTURE_3: DynamicImage = num_texture("3");
    static ref NUM_TEXTURE_4: DynamicImage = num_texture("4");
    static ref NUM_TEXTURE_INVALID: DynamicImage = num_texture("invalid");
    static ref NUM_TEXTURE_UNKNOWN: DynamicImage = num_texture("unknown");
}

fn num_texture(name: &str) -> DynamicImage {
    ImageReader::open(format!("textures/{}.png", name))
        .unwrap()
        .decode()
        .unwrap()
}
