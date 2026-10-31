//! XNA Game Studio XNB format parser and decompressor.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum XnbError {
    #[error("Invalid XNB magic (expected 'XNB')")]
    InvalidMagic,
    #[error("Unsupported target platform")]
    UnsupportedPlatform,
    #[error("Unsupported compression format")]
    UnsupportedCompression,
}

pub struct XnbReader;

impl XnbReader {
    pub fn is_xnb(bytes: &[u8]) -> bool {
        bytes.len() >= 3 && &bytes[0..3] == b"XNB"
    }
}
