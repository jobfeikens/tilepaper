use std::cmp::Ordering;
use std::error::Error;
use std::fmt::{Display, Formatter};
use crate::matrix::Matrix;
use crate::render::texture::Texture;
use crate::tile::Tile;
use blake3;
use grid::Grid;
use image::{
    DynamicImage, ImageBuffer, ImageReader, RgbImage, Rgba, imageops,
};
use std::rc::Rc;
use lazy_static::lazy_static;
use crate::invalid::InvalidValue;

pub struct LevelSprite {
    pixels: RgbImage,
}

#[derive(Debug)]
pub enum LoadLevelError {
    Io(std::io::Error),
    Image(image::ImageError),
}

type Result<T> = std::result::Result<T, LoadLevelError>;

pub struct HashedImage {
    pub image: ImageBuffer<Rgba<u8>, Vec<u8>>,
    hash: blake3::Hash,
}

impl PartialEq for HashedImage {
    fn eq(&self, other: &Self) -> bool {
        self.hash.as_bytes() == other.hash.as_bytes()
    }
}

impl Eq for HashedImage {}

// Implement PartialOrd and Ord
impl PartialOrd for HashedImage {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HashedImage {
    fn cmp(&self, other: &Self) -> Ordering {
        self.hash.as_bytes().cmp(other.hash.as_bytes())
    }
}

pub fn tiles_from_level(
    level_image: &str,
) -> Result<Vec<Rc<Tile<Rc<HashedImage>>>>> {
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
            grid[(row, col)] = imageops::crop_imm(
                &image,
                col as u32 * sprite_width,
                row as u32 * sprite_height,
                sprite_width,
                sprite_height,
            )
            .to_image();
        }
    }

    // Calculate hash of each sprite so they can be compared for equality
    let grid_hash = grid.map(|image| {
        let mut hasher = blake3::Hasher::new();
        hasher.update(image.as_raw());
        Rc::new(HashedImage {
            image,
            hash: hasher.finalize(),
        })
    });

    let mut tiles = grid_hash
        .indexed_iter()
        // Exclude outside rim because they have no outer neighbours
        .filter(|((row, col), _)| {
            row != &0 && col != &0 && row != &(rows - 1) && col != &(cols - 1)
        })
        .map(|((row, col), sprite)| {
            Tile::new(
                Matrix::new_from_array([
                    grid_hash[(row - 1, col - 1)].clone(),
                    grid_hash[(row, col - 1)].clone(),
                    grid_hash[(row + 1, col - 1)].clone(),
                    grid_hash[(row - 1, col)].clone(),
                    grid_hash[(row, col)].clone(),
                    grid_hash[(row + 1, col)].clone(),
                    grid_hash[(row - 1, col + 1)].clone(),
                    grid_hash[(row, col + 1)].clone(),
                    grid_hash[(row + 1, col + 1)].clone(),
                ]),
                sprite.clone(),
            )
        })
        .collect::<Vec<_>>();

    // Step 2: Sort by matrix to group duplicates
    tiles.sort_by(|a, b| a.matrix.cmp(&b.matrix));

    // Deduplicate list of grid of connections,
    // increasing the frequency of each connection
    tiles.dedup_by(|tile1, tile2| {
        if tile1.matrix.eq(&tile2.matrix) {
            tile2.increment_frequency();
            true
        } else {
            false
        }
    });

    let tile_refs: Vec<Rc<Tile<_>>> = tiles.into_iter().map(Rc::new).collect();

    for tile_rc in &tile_refs {
        tile_rc.calculate_adjacencies(&tile_refs);
    }

    Ok(tile_refs)
}

impl Texture for LevelSprite {
    const WIDTH: u32 = 0;
    const HEIGHT: u32 = 0;

    fn as_pixels(&self) -> &DynamicImage {
        todo!()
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

impl InvalidValue for Rc<HashedImage> {

    fn invalid() -> Self {
        Rc::new(HashedImage {
            image: ImageReader::open("textures/invalid2.png").unwrap().decode().unwrap().into_rgba8(),
            hash: blake3::Hasher::new().finalize()
        })
    }
}





