//! Terraria asset loading: XNB extraction, sprite sheets, textures, and sounds.

pub mod atlas;
pub mod font;
pub mod manager;
pub mod texture;
pub mod xnb;

pub mod prelude {
    pub use crate::atlas::{AtlasRect, TextureAtlas};
    pub use crate::manager::AssetManager;
    pub use crate::texture::RgbaTexture;
    pub use crate::xnb::{XnbError, XnbReader};
}
