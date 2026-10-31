# Network Packet Fixtures

This directory houses binary captures and test fixtures of vanilla Terraria 1.4 network packets.

## Packet Inventory
- Terraria 1.4 defines over 140 packet types identified by the message ID header byte:
  - `Packet 0x01` (`ConnectRequest`): Client sends version string (e.g. `Terraria279`).
  - `Packet 0x02` (`Disconnect`): Server kicks or terminates connection with reason.
  - `Packet 0x03` (`ContinueConnecting`): Server assigns client ID slot (0-255).
  - `Packet 0x04` (`PlayerInfo`): Sync player appearance, hairstyle, colors, difficulty.
  - `Packet 0x07` (`WorldData`): World time, day/night flags, moon phase, world dimensions, boss flags.
  - `Packet 0x0A` (`SectionTileFrame`): Streaming tile chunks to client.

## Validation Usage
Integration tests parse raw captured streams through `PacketCodec::decode()` to verify exact byte alignment, variable-length integer decoding, and string UTF-8 validation.
