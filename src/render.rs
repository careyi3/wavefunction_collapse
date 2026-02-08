use image::{ImageBuffer, Rgba, RgbaImage};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

pub struct TileSet {
    pub tiles: HashMap<String, RgbaImage>,
    pub tile_size: u32,
}

impl TileSet {
    pub fn load_from_dir<P: AsRef<Path>>(dir: P, tile_size: u32) -> io::Result<Self> {
        let mut tiles = HashMap::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "png").unwrap_or(false) {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    let img = image::open(&path).expect("Failed to open tile").to_rgba8();
                    tiles.insert(stem.to_string(), img);
                }
            }
        }
        Ok(TileSet { tiles, tile_size })
    }

    pub fn get(&self, key: &str) -> Option<&RgbaImage> {
        self.tiles.get(key)
    }
}

pub fn render_grid(
    grid: &HashMap<(i32, i32), String>,
    tileset: &TileSet,
    width: i32,
    height: i32,
    scale: u32,
) -> RgbaImage {
    let out_width = width as u32 * tileset.tile_size * scale;
    let out_height = height as u32 * tileset.tile_size * scale;
    let mut img = ImageBuffer::from_pixel(out_width, out_height, Rgba([255, 255, 255, 0]));
    for y in 0..height {
        for x in 0..width {
            if let Some(tile) = grid.get(&(x, y)) {
                if let Some(tile_img) = tileset.get(tile) {
                    for ty in 0..tileset.tile_size {
                        for tx in 0..tileset.tile_size {
                            let px = tile_img.get_pixel(tx, ty);
                            let ox = x as u32 * tileset.tile_size * scale + tx * scale;
                            let oy = y as u32 * tileset.tile_size * scale + ty * scale;
                            for sy in 0..scale {
                                for sx in 0..scale {
                                    img.put_pixel(ox + sx, oy + sy, *px);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    img
}
