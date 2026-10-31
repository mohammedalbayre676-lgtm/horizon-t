# Physics Validation Fixtures

This directory contains deterministic simulation scenario fixtures used by `PhysicsHarness` to assert mathematical parity with Terraria 1.4 collision and movement physics.

## Physics Principles in Terraria 1.4

1. **Fixed Timestep**: Simulation advances at 60 Hz ($\Delta t = \frac{1}{60} \approx 0.016666\text{s}$).
2. **Tile Grid Coordinates**: Each tile is $16 \times 16$ world pixels.
3. **Collision Detection**: 
   - Axis-Aligned Bounding Box (AABB) against solid tiles.
   - Half-blocks: Top 8 pixels empty, bottom 8 pixels solid (or vice-versa when hammered).
   - Slopes:
     - `SlopeDownRight` (slope = 1): Solid below diagonal line $y = x$.
     - `SlopeDownLeft` (slope = -1): Solid below diagonal line $y = 16 - x$.
     - `SlopeUpRight`: Solid above diagonal line.
     - `SlopeUpLeft`: Solid above diagonal line.
   - Stepping: Entities with `step_height >= 8` smoothly walk over half-blocks and slopes without vertical bounce.
4. **Fluid Drag**:
   - Air: Standard gravity ($g \approx 0.4 \text{ px/tick}^2$), terminal velocity ($\approx 10.0 \text{ px/tick}$).
   - Water: $0.5\times$ gravity, drag coefficient $0.8$.
   - Honey: Strong viscosity drag ($0.25\times$ speed, $0.1\times$ gravity).
   - Lava: Denser than water, standard drag.

## Fixture Descriptions

- `flat_ground_friction.json`: Entity running horizontally across flat solid blocks, releasing input, decelerating to a stop under ground friction.
- `slope_step_stairs.json`: Entity running into a series of hammered half-blocks and 45-degree slope tiles; validates smooth step-up and sliding down.
- `fluid_viscosity_drag.json`: Entity falling through columns of air, water, honey, and lava; validates velocity curves against vanilla step data.
