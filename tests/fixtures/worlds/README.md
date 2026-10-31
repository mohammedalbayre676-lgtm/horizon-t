# World Parsing Test Fixtures

This directory contains test fixture files for validating the `.wld` deserializer and serializer.

## Fixture Manifest

- `world_header_schema.json`: Formal JSON schema specifying all required 1.4+ world header fields, bitmasks, and types.
- `minimal_v1449.wld`: Minimal viable Terraria 1.4.4.9 world file (mock or synthetic) containing valid file magic (`relogic` / `0x02796c6572`), version header (`279` for 1.4.4.9), world dimensions, and valid RLE tile stream.
- `corrupted_header_magic.wld`: Header with invalid magic bytes to verify graceful rejection (`Err(WorldError::InvalidMagic)`).
- `truncated_tile_section.wld`: Valid header, but tile section cuts off unexpectedly to verify EOF protection.
- `tile_rle_patterns.bin`: Isolated binary RLE tile runs representing:
  - Long homogenous runs (> 255 identical tiles, testing 2-byte RLE length encoding).
  - Mixed tile types with half-blocks and slope flags.
  - Alternating wire and liquid bits.

## Provenance and Licensing
Vanilla test worlds must be stripped of proprietary art/audio assets and contain solely procedural map geometry or synthetic test tiles.
