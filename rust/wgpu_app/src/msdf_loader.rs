use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct MsdfGlyph {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    #[serde(rename = "xoffset")]
    pub x_offset: i32,
    #[serde(rename = "yoffset")]
    pub y_offset: i32,
    #[serde(rename = "xadvance")]
    pub advance: i32,
}

pub struct MsdfFont {
    pub texture_path: PathBuf,
    pub glyphs: HashMap<char, MsdfGlyph>,
    pub sdf_scale: f32,
}

pub fn load_msdf_font(path: impl AsRef<Path>) -> io::Result<MsdfFont> {
    #[derive(Deserialize)]
    struct FontFile {
        pages: [PathBuf; 1],
        chars: Vec<GlyphEntry>,
        #[serde(rename = "distanceField")]
        distance_field: DistanceField,
    }

    #[derive(Deserialize)]
    struct GlyphEntry {
        id: u32,
        #[serde(flatten)]
        glyph: MsdfGlyph,
    }

    #[derive(Deserialize)]
    struct DistanceField {
        #[serde(rename = "distanceRange")]
        distance_range: f32,
    }

    let path = path.as_ref();
    let font: FontFile = serde_json::from_slice(&fs::read(path)?)?;
    let mut glyphs = HashMap::new();
    for entry in font.chars {
        let character = char::from_u32(entry.id).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid glyph code point")
        })?;
        glyphs.insert(character, entry.glyph);
    }
    Ok(MsdfFont {
        texture_path: path.with_file_name(&font.pages[0]),
        glyphs,
        sdf_scale: font.distance_field.distance_range,
    })
}
