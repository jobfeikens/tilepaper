use crate::matrix::Matrix;
use crate::render::texture::Texture;
use crate::tile::Tile;
use grid::Grid;
use image::{DynamicImage, ImageBuffer, ImageReader, RgbImage, Rgba, imageops};
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct LevelSprite(Rc<ImageBuffer<Rgba<u8>, Vec<u8>>>);

#[derive(Debug)]
pub enum LoadLevelError {
    Io(std::io::Error),
    Image(image::ImageError),
}

type Result<T> = std::result::Result<T, LoadLevelError>;

pub fn tiles_from_level(level_image: &str) -> Result<Vec<Tile<LevelSprite>>> {
    let image = ImageReader::open(level_image)?.decode()?;
    // TODO: detect dimensions by trying various sizes (8, 16, 32, etc..)

    let sprite_width = 16;
    let sprite_height = 16;

    let rows = (image.height() / sprite_height) as usize;
    let cols = (image.width() / sprite_width) as usize;

    let mut grid = Grid::new(rows, cols);

    // Iterate through each 8x8 sprite of the image and put the into the grid
    for row in 0..rows {
        for col in 0..cols {
            grid[(row, col)] = Rc::new(
                imageops::crop_imm(
                    &image,
                    col as u32 * sprite_width,
                    row as u32 * sprite_height,
                    sprite_width,
                    sprite_height,
                )
                .to_image(),
            );
        }
    }

    // Create a 3x3 matrix for each tile in the grid
    let tiles = grid
        .indexed_iter()
        // Exclude outside rim because they have no outer neighbours
        .filter(|((row, col), _)| {
            row != &0 && col != &0 && row != &(rows - 1) && col != &(cols - 1)
        })
        .map(|((row, col), _)| {
            Matrix::new_from_array([
                LevelSprite(grid[(row - 1, col - 1)].clone()),
                LevelSprite(grid[(row, col - 1)].clone()),
                LevelSprite(grid[(row + 1, col - 1)].clone()),
                LevelSprite(grid[(row - 1, col)].clone()),
                LevelSprite(grid[(row, col)].clone()),
                LevelSprite(grid[(row + 1, col)].clone()),
                LevelSprite(grid[(row - 1, col + 1)].clone()),
                LevelSprite(grid[(row, col + 1)].clone()),
                LevelSprite(grid[(row + 1, col + 1)].clone()),
            ])
        })
        .fold(HashMap::new(), |mut matrices, matrix| {
            *matrices.entry(matrix).or_insert_with(|| 0) += 1;
            matrices
        })
        .into_iter()
        .map(|(matrix, count)| Tile::new2(matrix, count))
        .collect();

    Ok(tiles)
}

impl Texture<Rgba<u8>, Vec<u8>> for LevelSprite {
    fn width() -> u32 {
        16
    }

    fn height() -> u32 {
        16
    }

    fn render(&self) -> &ImageBuffer<Rgba<u8>, Vec<u8>> {
        self.0.as_ref()
    }

    fn render_invalid() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        ImageBuffer::from_pixel(
            Self::width(),
            Self::height(),
            Rgba([255, 0, 0, 255]),
        )
    }
}

impl Error for LoadLevelError {}

impl Display for LoadLevelError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadLevelError::Io(e) => e.fmt(f),
            LoadLevelError::Image(e) => e.fmt(f),
        }
    }
}

impl From<std::io::Error> for LoadLevelError {
    fn from(value: std::io::Error) -> Self {
        LoadLevelError::Io(value)
    }
}

impl From<image::ImageError> for LoadLevelError {
    fn from(value: image::ImageError) -> Self {
        LoadLevelError::Image(value)
    }
}
