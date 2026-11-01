# Terraria Behavioral & Format Compatibility Matrix

Statuses:
- **Not implemented**
- **Researching**
- **Partially implemented**
- **Implemented but unverified**
- **Verified compatible**
- **Blocked**

| Feature / Subsystem | Target Version | Status | Notes |
|---|---|---|---|
| **World File Detection (.wld)** | 1.4.x (v279-v315) | **Verified compatible** | Agent 05 implemented header validation & section routing in `crates/world_format` |
| **World Tile Unpacking (RLE)** | 1.4.x (v279-v315) | **Verified compatible** | Agent 05 implemented 4-tier flag decoding, RLE, framing, walls, liquids, slopes |
| **Local Asset Decoding (.xnb)** | XNA 4.0 / Reach | **Researching** | Texture2D LZX decompression & RGBA conversion |
| **Tile Coordinates & Chunk Storage** | Native Rust | **Researching** | 16x16 px per tile, 32x32 tiles per chunk |
| **Camera & Viewport Projection** | Native Rust | **Researching** | Orthographic 2D camera with subpixel tracking |
| **Player Locomotion & Physics** | Terraria 1.4 | **Not implemented** | Planned for M2 |
| **Tile Collision & Slopes** | Terraria 1.4 | **Not implemented** | Planned for M2 |
| **Tile Mining & Placement** | Terraria 1.4 | **Not implemented** | Planned for M2 |
| **50-slot Inventory & Hotbar** | Terraria 1.4 | **Not implemented** | Planned for M3 |
| **Proximity Crafting** | Terraria 1.4 | **Not implemented** | Planned for M3 |
| **Enemy AI & Spawning** | Terraria 1.4 | **Not implemented** | Planned for M4 |
| **Cellular Lighting (RGB)** | Terraria 1.4 | **Not implemented** | Planned for M5 |
| **Fluid Simulation** | Terraria 1.4 | **Not implemented** | Planned for M5 |
| **Multiplayer Sync** | Terraria 1.4 | **Not implemented** | Planned for M7 |
