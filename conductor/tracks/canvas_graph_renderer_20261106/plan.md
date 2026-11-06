# Implementation Plan: Canvas DAG Graph Renderer (Task 4)

## Phase 1: Canvas Geometry & Curves
- [x] Task: Implement node and edge coordinate math with unit tests <!-- skills: test-driven-development, rust-master -->
    - [x] Calculate `(x, y)` points from `lane` and `row`
    - [x] Calculate cubic Bézier control points for `Fork` and `Merge` transitions
- [x] Task: Implement `src/ui/graph_canvas.rs` drawing primitives <!-- skills: rust-master, senior-frontend -->
    - [x] Implement `canvas::Program` and `canvas::Cache`
    - [x] Draw Straight, Fork, and Merge curves with lane-indexed palettes
    - [x] Draw commit nodes and branch labels
- [x] Task: Conductor - User Manual Verification 'Phase 1: Canvas Geometry & Curves' (Protocol in workflow.md)

## Phase 2: Ghost Node & Text Annotation
- [x] Task: Add dirty state ghost node rendering at row -1 <!-- skills: senior-frontend, rust-master -->
    - [x] Dashed circle rendering
    - [x] Visual distinction for uncommitted work
- [x] Task: Render commit summaries and agent badges <!-- skills: senior-frontend, rust-master -->
    - [x] Layout text typography alongside nodes
    - [x] Render pill badges for AI agent co-authors
- [x] Task: Verify cache invalidation and zero idle CPU <!-- skills: performance-optimization, rust-master -->
- [x] Task: Conductor - User Manual Verification 'Phase 2: Ghost Node & Text Annotation' (Protocol in workflow.md)
