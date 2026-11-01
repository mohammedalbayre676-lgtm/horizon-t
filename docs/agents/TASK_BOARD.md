# Project Terraria-Rust: Task Board

## Active Tasks (Milestone 0: Foundation & Environment)

| Task ID | Assignee | Description | Status | Deliverable |
|---|---|---|---|---|
| **TASK-001** | Agent 01 | Inspect Terraria reference installation (1.4.5.0), verify assets & file structures | In Progress | `docs/reference-analysis.md` |
| **TASK-002** | Agent 02 | Architect Cargo multi-crate workspace, coordinate systems, tick loop, and shared traits | In Progress | `docs/architecture.md` |
| **TASK-003** | Agent 03 | Design wgpu 2D rendering pipeline, batched tile quads, camera, and XNB asset loader | In Progress | `docs/rendering-design.md` |
| **TASK-004** | Agent 04 | Set up CI configuration (.github/workflows/ci.yml), build & test documentation | Completed | `docs/build-and-test.md` |
| **TASK-005** | Orchestrator | Configure Rust toolchain on host (resolving path encoding & linker configuration) | In Progress | Host toolchain verified |
| **TASK-006** | Orchestrator | Create initial Cargo workspace and compile `apps/terraria_rust` minimal binary | Queued (M0) | `Cargo.toml` & minimal app |

## Active Tasks (Milestone 1: World File Compatibility)

| Task ID | Assignee | Description | Status | Deliverable |
|---|---|---|---|---|
| **TASK-101** | Agent 05 | Implement `.wld` header validation and decompression stream in `crates/world_format` | Completed | `crates/world_format/src/header.rs` |
| **TASK-102** | Agent 05 | Parse tile arrays with 2-byte RLE run-length encoding into `World` chunk data | Completed | `crates/world_format/src/tiles.rs` |
| **TASK-103** | Agent 05 | Write automated unit tests with synthetic and real `.wld` test fixtures | Completed | `crates/world_format/src/lib.rs`, `tests/` |

## Active Tasks (Milestone 2: Player Locomotion and Mechanics)

| Task ID | Assignee | Description | Status | Deliverable |
|---|---|---|---|---|
| **TASK-201** | Agent 07 | Implement authentic Terraria player movement mechanics, variable jump height, friction, fast-fall, and smooth camera follow | Completed | `crates/player/src/controller.rs`, `crates/player/src/player_state.rs` |

