# Subsystem Dependency Graph

```mermaid
graph TD
    A01[Agent 01: Reference Analysis] --> A05[Agent 05: World Format]
    A01 --> A03[Agent 03: Asset Loader]
    A02[Agent 02: Architecture & Core] --> A06[Agent 06: Tile & Chunk]
    A02 --> A08[Agent 08: Physics]
    A02 --> A09[Agent 09: Items]
    A06 --> A05
    A06 --> A03
    A08 --> A07[Agent 07: Player Movement]
    A07 --> A12[Agent 12: Combat]
    A09 --> A10[Agent 10: Crafting]
    A06 --> A14[Agent 14: Lighting]
    A06 --> A15[Agent 15: Liquids]
    A06 --> A13[Agent 13: World Generation]
    A11[Agent 11: NPC & Enemy AI] --> A12
    A04[Agent 04: Build & CI] --> A20[Agent 20: QA & Release]
    A19[Agent 19: Optimization] --> A03
    A19 --> A06
    A18[Agent 18: Multiplayer] --> A02
    A18 --> A06
    A18 --> A07
```

## Activation Constraints

1. **Phase 1 (Milestone 0 - Active)**:
   - Agents 01, 02, 03, 04 provide foundational specs, workspace layout, CI, and reference data.
2. **Phase 2 (Milestone 1 - World Compatibility)**:
   - Activate Agent 05 (World Format) and Agent 06 (Tile & Chunk) once Core/World traits are established.
3. **Phase 3 (Milestone 2 - Playable Renderer)**:
   - Activate Agent 07 (Player Movement) and Agent 08 (Physics) to connect movement with the wgpu world renderer.
4. **Phase 4 (Milestones 3-6 - Core Gameplay & Simulation)**:
   - Activate Agents 09-17 in dependency order.
5. **Phase 5 (Milestones 7-8 - Multiplayer & Optimization)**:
   - Activate Agents 18-20 for networking, profiling, and release packaging.
