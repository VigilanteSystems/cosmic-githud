# Spec: Remove unused popup/graph canvas code

## Problem

Legacy/unused UI surface code remains compiled:

- `src/ui/graph_canvas.rs` defines a DAG canvas renderer but is not wired into the active HUD/settings views (handover: "graph_canvas and `view_popup` are still compiled and unused by `view_window`").
- `GitHudApp` keeps `popup_id: Option<Id>` state and popup-close handling paths, but no active popup window/view is produced.

Dead code increases maintenance and compile surface and can confuse future changes.

## Goals

- Remove or isolate unused canvas/popup code so the active UI path is clear.
- Preserve current HUD, settings, tray, and IPC behavior exactly.

## Non-goals

- Reintroducing a popup/applet panel view.
- New graph visualization features.

## Approach (proposed)

- Confirm unused symbols/paths with `cargo`/`rg` (ensure no runtime use).
- Delete `graph_canvas` module and its export if fully dead; remove `popup_id` and related match arms/messages handling only if unused. If any API must remain for compatibility, gate with `#[allow(dead_code)]` narrowly and document why (prefer removal).
- Update module declarations and tests as needed.

## Acceptance

- No references to removed dead code remain; build/tests/clippy clean.
- HUD/settings behavior unchanged.
- Binary size/compile surface modestly reduced (informational).
