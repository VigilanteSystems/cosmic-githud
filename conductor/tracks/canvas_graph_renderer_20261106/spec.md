# Specification: Canvas DAG Graph Renderer (Task 4)

## Overview
Implement the custom `iced` canvas renderer (`src/ui/graph_canvas.rs`) that draws the `DagLayout` computed by the layout engine. Uses Bézier curves, lane-colored nodes, pulsating ghost node for uncommitted changes, and zero-idle CPU caching.

## Functional Requirements
1. **Canvas Program (`src/ui/graph_canvas.rs`)**:
   - Implement `cosmic::iced::widget::canvas::Program`.
   - Wrap drawing operations in `cosmic::iced::widget::canvas::Cache`.
   - Invalidate cache only when `DagLayout` changes or on theme change.
2. **Node Geometry & Drawing**:
   - Draw commit nodes as filled circles with stroke outlines.
   - Position nodes based on `lane` (X coordinate) and `row` (Y coordinate) with configurable spacing.
   - Color nodes by lane index using a distinct, theme-friendly palette.
3. **Edge Geometry & Curves**:
   - Render `Straight` edges as vertical lines.
   - Render `Fork` and `Merge` edges as smooth cubic Bézier curves (never sharp 90-degree corners).
   - Use the appropriate color index per edge specification.
4. **Ghost Node for Dirty Trees**:
   - When `DagLayout.has_uncommitted_changes` is true, render a dashed circle at `row = -1` above current HEAD.
   - Animate subtle pulsation or highlight to signal uncommitted edits.
5. **Labels & Badges**:
   - Render commit summary, branch labels, and agent badges (`Agent:`, `Co-authored-by:`) alongside commit nodes.

## Acceptance Criteria
- Canvas properly draws multi-branch topologies without visual clipping.
- Cubic Bézier curves cleanly connect parent and child nodes.
- Ghost node renders only when uncommitted changes exist.
- Idle CPU consumption remains at 0.0% while watching an idle repository.
- `cargo check` and `cargo test` pass.

## Out of Scope
- Wayland layer-shell surface creation (handled in Track 5).
