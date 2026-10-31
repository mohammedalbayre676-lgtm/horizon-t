//! Terraria asset loading: XNB extraction, sprite sheets, textures, and sounds.

pub mod texture;
pub mod xnb;

pub mod prelude {
    pub use crate::texture::RgbaTexture;
    pub use crate::xnb::{XnbError, XnbReader};
}
