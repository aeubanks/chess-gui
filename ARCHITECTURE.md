# Architecture

## Module Ownership

- `src/lib.rs`: Crate root re-exporting the pure board and drag-session API.
- `src/board.rs`: Core domain types (`Color`, `PieceKind`, `Piece`, `Square`, `BoardSize`, `Board`) and interactive drag-session state (`DragSource`, `DragState`, `BoardSession`).
- `src/main.rs`: Native `eframe` binary entrypoint launching `ChessApp`.
- `src/ui.rs`: `eframe::App` shell (`ChessApp`), `BoardLayout` coordinate/hit-test mapping, controls panel, piece palette, and drag-and-drop pointer wiring.
- `src/pieces.rs`: Vector piece silhouette renderer built on `egui::Painter` primitives.

## Dependency Boundaries

- `src/board.rs` has zero external dependencies and no UI or rendering knowledge.
- The GUI shell (`src/main.rs`, `src/ui.rs`, `src/pieces.rs`) depends one-way on `chess_gui::board`; `board` never imports `eframe` or `egui`.
- All board mutations during interactive use flow through `BoardSession`; `Board` is exposed read-only from `BoardSession`.

## Invariants

- **Bounded dimensions**: `BoardSize` enforces `1..=16` on both `rows` and `cols` via its smart constructor (`BoardSize::new`).
- **Grid storage**: `Board` keeps `cells.len() == usize::from(size.rows()) * usize::from(size.cols())` in row-major order, where row `0` is the top edge (Black's back rank in standard 8x8) and column `0` is the left edge.
- **Freeform placement**: No chess rules, legal-move checks, or turn state exist; moves overwrite any destination piece and same-square moves are no-ops.
- **Transactional drags**: Starting a drag in `BoardSession` leaves `Board` unmodified until `drop_drag` commits it (moving, spawning, or removing an off-board drop) or `stamp_drag` places a copy onto a square mid-drag. Stamped copies persist across subsequent `drop_drag` and `cancel_drag`; stamping a board-origin drag onto its own origin square detaches the drag to `DragSource::Palette`. Canceling a drag or running any board-level command (`resize`, `clear`, `reset_standard`) clears active drag state.
- **Exhaustive domain matching**: `Color`, `PieceKind`, and `DragSource` are closed enums matched without wildcard arms.
