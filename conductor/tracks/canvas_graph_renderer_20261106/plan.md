# Implementation Plan: Canvas DAG Graph Renderer (Task 4)

## Phase 1: Canvas Geometry & Curves
- [ ] Task: Implement node and edge coordinate math with unit tests <!-- skills: test-driven-development, rust-master -->
    - [ ] Calculate `(x, y)` points from `lane` and `row`
    - [ ] Calculate cubic Bézier control points for `Fork` and `Merge` transitions
- [ ] Task: Implement `src/ui/graph_canvas.rs` drawing primitives <!-- skills: rust-master, senior-frontend -->
    - [ ] Implement `canvas::Program` and `canvas::Cache`
    - [ ] Draw Straight, Fork, and Merge curves with lane-indexed palettes
    - [ ] Draw commit nodes and branch labels
- [ ] Task: Conductor - User Manual Verification 'Phase 1: Canvas Geometry & Curves' (Protocol in workflow.md)

## Phase 2: Ghost Node & Text Annotation
- [ ] Task: Add dirty state ghost node rendering at row -1 <!-- skills: senior-frontend, rust-master -->
    - [ ] Dashed circle rendering
    - [ ] Visual distinction for uncommitted work
- [ ] Task: Render commit summaries and agent badges <!-- skills: senior-frontend, rust-master -->
    - [ ] Layout text typography alongside nodes
    - [ ] Render pill badges for AI agent co-authors
- [ ] Task: Verify cache invalidation and zero idle CPU <!-- skills: performance-optimization, rust-master -->
- [ ] Task: Conductor - User Manual Verification 'Phase 2: Ghost Node & Text Annotation' (Protocol in workflow.md)
