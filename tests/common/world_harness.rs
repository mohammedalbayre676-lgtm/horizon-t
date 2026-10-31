//! World Parsing Test Harness & Fixture Utilities
//!
//! Provides deterministic loading, schema validation, and snapshot assertion helpers
//! for Terraria 1.4 `.wld` binary files.

use std::fs;
use std::path::{Path, PathBuf};

/// Relogic world header magic signature: 7 bytes "relogic" followed by file type 0x02.
pub const WORLD_FILE_MAGIC: &[u8; 8] = b"relogic\x02";

/// World fixture loading and inspection helper.
pub struct WorldFixtureLoader {
    fixtures_dir: PathBuf,
}

impl Default for WorldFixtureLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldFixtureLoader {
    /// Initializes a loader pointing to the canonical `tests/fixtures/worlds` directory.
    pub fn new() -> Self {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| ".".to_string());
        let fixtures_dir = Path::new(&manifest_dir)
            .join("tests")
            .join("fixtures")
            .join("worlds");
        Self { fixtures_dir }
    }

    /// Returns the absolute path to a named world fixture.
    pub fn fixture_path(&self, fixture_name: &str) -> PathBuf {
        self.fixtures_dir.join(fixture_name)
    }

    /// Reads raw binary bytes of a world fixture file.
    pub fn load_raw_fixture(&self, fixture_name: &str) -> Result<Vec<u8>, std::io::Error> {
        let path = self.fixture_path(fixture_name);
        fs::read(&path)
    }

    /// Reads the JSON header schema fixture.
    pub fn load_header_schema(&self) -> Result<String, std::io::Error> {
        let path = self.fixtures_dir.join("world_header_schema.json");
        fs::read_to_string(path)
    }

    /// Fast validation of raw world header magic signature.
    pub fn validate_magic_bytes(bytes: &[u8]) -> Result<u32, &'static str> {
        if bytes.len() < 24 {
            return Err("World stream smaller than minimum header size");
        }
        if &bytes[0..8] != WORLD_FILE_MAGIC {
            return Err("Invalid magic header: expected 'relogic\\x02'");
        }
        // Extract format version at byte offset 8..12 (little-endian u32)
        let version = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        Ok(version)
    }
}

/// Assert macro for validating world dimensions
#[macro_export]
macro_rules! assert_world_dimensions {
    ($width:expr, $height:expr) => {
        assert!(
            ($width == 4200 && $height == 1200)   // Small
                || ($width == 6400 && $height == 1800) // Medium
                || ($width == 8400 && $height == 2400) // Large
                || ($width > 0 && $height > 0 && $width % 200 == 0),
            "Invalid world dimensions: {}x{}",
            $width,
            $height
        );
    };
}
