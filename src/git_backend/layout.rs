//! Deterministic Git DAG swimlane layout.
//!
//! Commits are ordered newest-first (`row = 0` is the newest). An
//! `active_lanes` vector remembers which commit each column is waiting for.
//! The first parent continues the current lane. A parent that already owns
//! another lane is a merge, and the current lane is freed. Every later parent
//! opens the first free lane (a fork). Lanes freed by a root are reused.

use std::collections::{HashMap, HashSet};

use crate::model::{CommitId, DagLayout, EdgeType, GraphEdge, PositionedNode, RawCommit};

struct PendingEdge {
    from_lane: usize,
    from_row: usize,
    to_id: String,
    edge_type: EdgeType,
    color_idx: usize,
}

struct Link<'a> {
    active: &'a mut Vec<Option<CommitId>>,
    known: &'a HashSet<String>,
    placed: &'a HashMap<String, (usize, usize)>,
    pending: &'a mut Vec<PendingEdge>,
}

/// Lay out `commits` into swimlanes.
///
/// Timestamp descending is the row order. Equal timestamps break ties by
/// `CommitId` ascending, so the same set always produces the same picture.
/// `has_uncommitted_changes` is left `false`; the caller sets it from the
/// index watcher.
///
/// A parent that is not in `commits` (a truncated history window) ends the
/// lane and produces no edge. A parent that was already placed, because its
/// timestamp is newer than its child, is connected to that existing node and
/// does not reserve a lane again.
#[must_use]
pub fn compute_layout(mut commits: Vec<RawCommit>) -> DagLayout {
    commits.sort_by(|left, right| {
        right
            .timestamp
            .cmp(&left.timestamp)
            .then_with(|| left.id.0.cmp(&right.id.0))
    });

    let known: HashSet<String> = commits.iter().map(|commit| commit.id.0.clone()).collect();
    let mut active: Vec<Option<CommitId>> = Vec::new();
    let mut nodes: Vec<PositionedNode> = Vec::with_capacity(commits.len());
    let mut pending: Vec<PendingEdge> = Vec::new();
    let mut placed: HashMap<String, (usize, usize)> = HashMap::with_capacity(commits.len());

    for (row, commit) in commits.iter().enumerate() {
        let lane = find_lane(&active, &commit.id).unwrap_or_else(|| alloc_lane(&mut active));
        active[lane] = Some(commit.id.clone());
        placed.entry(commit.id.0.clone()).or_insert((lane, row));
        nodes.push(PositionedNode {
            commit: commit.clone(),
            lane,
            row,
            color_idx: lane,
        });

        let mut continued = false;
        let mut seen_parents: HashSet<&str> = HashSet::new();
        for parent in &commit.parents {
            if parent.0 == commit.id.0 || !seen_parents.insert(parent.0.as_str()) {
                continue;
            }
            let first_parent = !continued;
            continued = true;
            let mut link = Link {
                active: &mut active,
                known: &known,
                placed: &placed,
                pending: &mut pending,
            };
            link_parent(&mut link, lane, row, parent, first_parent);
        }
        if !continued {
            active[lane] = None;
        }
    }

    let edges = pending
        .into_iter()
        .filter_map(|edge| {
            let (to_lane, to_row) = placed.get(&edge.to_id).copied()?;
            Some(GraphEdge {
                from_lane: edge.from_lane,
                from_row: edge.from_row,
                to_lane,
                to_row,
                color_idx: edge.color_idx,
                edge_type: edge.edge_type,
            })
        })
        .collect();

    let max_lanes = nodes.iter().map(|node| node.lane + 1).max().unwrap_or(0);

    DagLayout {
        nodes,
        edges,
        has_uncommitted_changes: false,
        max_lanes,
    }
}

fn link_parent(
    link: &mut Link<'_>,
    from_lane: usize,
    from_row: usize,
    parent: &CommitId,
    first_parent: bool,
) {
    // Copy lookups out before mutating `link`. Holding `placed` or `active`
    // across `push_edge` would borrow `link` twice.
    let already_placed = link.placed.get(&parent.0).map(|position| position.0);
    if let Some(to_lane) = already_placed {
        // The parent already has a node on an earlier row (clock skew).
        push_edge(link.pending, from_lane, from_row, parent, to_lane, false);
        if first_parent {
            link.active[from_lane] = None;
        }
        return;
    }

    if !link.known.contains(&parent.0) {
        if first_parent {
            link.active[from_lane] = None;
        }
        return;
    }

    let reserved = find_lane(link.active, parent);
    if let Some(to_lane) = reserved {
        push_edge(link.pending, from_lane, from_row, parent, to_lane, false);
        if first_parent && to_lane != from_lane {
            link.active[from_lane] = None;
        }
        return;
    }

    let to_lane = if first_parent {
        link.active[from_lane] = Some(parent.clone());
        from_lane
    } else {
        let opened = alloc_lane(link.active);
        link.active[opened] = Some(parent.clone());
        opened
    };
    push_edge(
        link.pending,
        from_lane,
        from_row,
        parent,
        to_lane,
        !first_parent,
    );
}

fn push_edge(
    pending: &mut Vec<PendingEdge>,
    from_lane: usize,
    from_row: usize,
    parent: &CommitId,
    to_lane: usize,
    opened_new_lane: bool,
) {
    let edge_type = if to_lane == from_lane {
        EdgeType::Straight
    } else if opened_new_lane {
        EdgeType::Fork
    } else {
        EdgeType::Merge
    };
    let color_idx = match edge_type {
        EdgeType::Fork => to_lane,
        EdgeType::Straight | EdgeType::Merge => from_lane,
    };
    pending.push(PendingEdge {
        from_lane,
        from_row,
        to_id: parent.0.clone(),
        edge_type,
        color_idx,
    });
}

fn find_lane(active: &[Option<CommitId>], id: &CommitId) -> Option<usize> {
    active.iter().position(|slot| slot.as_ref() == Some(id))
}

fn alloc_lane(active: &mut Vec<Option<CommitId>>) -> usize {
    if let Some(index) = active.iter().position(Option::is_none) {
        index
    } else {
        active.push(None);
        active.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::compute_layout;
    use crate::model::{CommitId, DagLayout, EdgeType, GraphEdge, RawCommit};

    fn commit(id: &str, parents: &[&str], timestamp: i64) -> RawCommit {
        RawCommit {
            id: CommitId(id.to_string()),
            parents: parents
                .iter()
                .map(|parent| CommitId((*parent).to_string()))
                .collect(),
            summary: id.to_string(),
            agent_badge: None,
            timestamp,
            branches: Vec::new(),
            is_head: false,
        }
    }

    fn node<'a>(layout: &'a DagLayout, id: &str) -> &'a crate::model::PositionedNode {
        layout
            .nodes
            .iter()
            .find(|node| node.commit.id.0 == id)
            .unwrap_or_else(|| panic!("missing node {id}"))
    }

    fn edge<'a>(layout: &'a DagLayout, from: &str, to: &str) -> &'a GraphEdge {
        let from_node = node(layout, from);
        let to_node = node(layout, to);
        layout
            .edges
            .iter()
            .find(|edge| {
                edge.from_lane == from_node.lane
                    && edge.from_row == from_node.row
                    && edge.to_lane == to_node.lane
                    && edge.to_row == to_node.row
            })
            .unwrap_or_else(|| panic!("missing edge {from} -> {to}"))
    }

    fn is_straight(edge: &GraphEdge) -> bool {
        matches!(edge.edge_type, EdgeType::Straight)
    }

    fn is_fork(edge: &GraphEdge) -> bool {
        matches!(edge.edge_type, EdgeType::Fork)
    }

    fn is_merge(edge: &GraphEdge) -> bool {
        matches!(edge.edge_type, EdgeType::Merge)
    }

    #[test]
    fn empty_history_is_an_empty_layout() {
        let layout = compute_layout(Vec::new());
        assert!(layout.nodes.is_empty());
        assert!(layout.edges.is_empty());
        assert_eq!(layout.max_lanes, 0);
        assert!(!layout.has_uncommitted_changes);
    }

    #[test]
    fn linear_history_stays_in_one_lane() {
        let layout = compute_layout(vec![
            commit("c", &[], 10),
            commit("a", &["b"], 30),
            commit("b", &["c"], 20),
        ]);

        assert_eq!(layout.max_lanes, 1);
        assert!(!layout.has_uncommitted_changes);
        for (index, id) in ["a", "b", "c"].iter().enumerate() {
            let placed = node(&layout, id);
            assert_eq!(placed.row, index);
            assert_eq!(placed.lane, 0);
            assert_eq!(placed.color_idx, 0);
        }
        let ab = edge(&layout, "a", "b");
        let bc = edge(&layout, "b", "c");
        assert!(is_straight(ab) && ab.color_idx == 0);
        assert!(is_straight(bc) && bc.color_idx == 0);
        assert_eq!(layout.edges.len(), 2);
    }

    /// ```text
    /// row 0  * M
    /// row 1  * | A
    /// row 2  | * B
    /// row 3  |/
    ///        * C
    /// ```
    #[test]
    fn branch_and_merge_uses_two_lanes() {
        let layout = compute_layout(vec![
            commit("b", &["c"], 20),
            commit("m", &["a", "b"], 40),
            commit("c", &[], 10),
            commit("a", &["c"], 30),
        ]);

        assert_eq!(node(&layout, "m").lane, 0);
        assert_eq!(node(&layout, "m").row, 0);
        assert_eq!(node(&layout, "a").lane, 0);
        assert_eq!(node(&layout, "a").row, 1);
        assert_eq!(node(&layout, "b").lane, 1);
        assert_eq!(node(&layout, "b").row, 2);
        assert_eq!(node(&layout, "c").lane, 0);
        assert_eq!(node(&layout, "c").row, 3);
        assert_eq!(layout.max_lanes, 2);
        assert!(!layout.has_uncommitted_changes);

        let mainline = edge(&layout, "m", "a");
        let fork = edge(&layout, "m", "b");
        let trunk = edge(&layout, "a", "c");
        let merge = edge(&layout, "b", "c");
        assert!(is_straight(mainline) && mainline.color_idx == 0);
        assert!(is_fork(fork) && fork.color_idx == 1);
        assert!(is_straight(trunk) && trunk.color_idx == 0);
        assert!(is_merge(merge) && merge.color_idx == 1);
        assert!(fork.to_row > fork.from_row);
        assert_eq!(layout.edges.len(), 4);
    }

    #[test]
    fn unmerged_tip_merges_into_the_reserved_base_lane() {
        let layout = compute_layout(vec![
            commit("a", &["c"], 30),
            commit("b", &["c"], 20),
            commit("c", &[], 10),
        ]);

        assert_eq!((node(&layout, "a").lane, node(&layout, "a").row), (0, 0));
        assert_eq!((node(&layout, "b").lane, node(&layout, "b").row), (1, 1));
        assert_eq!((node(&layout, "c").lane, node(&layout, "c").row), (0, 2));
        assert!(is_straight(edge(&layout, "a", "c")));
        assert!(is_merge(edge(&layout, "b", "c")));
        assert_eq!(layout.max_lanes, 2);
    }

    #[test]
    fn octopus_merge_opens_one_lane_per_extra_parent() {
        let layout = compute_layout(vec![
            commit("m", &["a", "b", "c"], 40),
            commit("a", &[], 30),
            commit("b", &[], 20),
            commit("c", &[], 10),
        ]);

        assert_eq!(node(&layout, "m").lane, 0);
        assert_eq!(node(&layout, "a").lane, 0);
        assert_eq!(node(&layout, "b").lane, 1);
        assert_eq!(node(&layout, "c").lane, 2);
        assert!(is_straight(edge(&layout, "m", "a")));
        assert!(is_fork(edge(&layout, "m", "b")));
        assert!(is_fork(edge(&layout, "m", "c")));
        assert_eq!(layout.max_lanes, 3);
    }

    #[test]
    fn a_finished_lane_is_reused_by_the_next_root() {
        let layout = compute_layout(vec![
            commit("a", &["b"], 40),
            commit("b", &[], 30),
            commit("c", &["d"], 20),
            commit("d", &[], 10),
        ]);

        assert_eq!(layout.max_lanes, 1);
        assert!(is_straight(edge(&layout, "a", "b")));
        assert!(is_straight(edge(&layout, "c", "d")));
        assert_eq!(layout.edges.len(), 2);
        assert_eq!(node(&layout, "c").lane, 0);
    }

    #[test]
    fn a_parent_outside_the_window_ends_the_lane() {
        let layout = compute_layout(vec![commit("a", &["missing"], 10)]);
        assert!(layout.edges.is_empty());
        assert_eq!(layout.max_lanes, 1);
        assert_eq!(node(&layout, "a").lane, 0);
    }

    #[test]
    fn a_newer_parent_does_not_pin_its_lane() {
        // C is the parent, but its timestamp is newer, so it is drawn first.
        let layout = compute_layout(vec![
            commit("c", &[], 50),
            commit("a", &["c"], 10),
            commit("b", &[], 5),
        ]);

        assert_eq!(node(&layout, "c").row, 0);
        assert_eq!(node(&layout, "a").lane, 0);
        assert_eq!(node(&layout, "b").lane, 0);
        assert!(is_straight(edge(&layout, "a", "c")));
        assert_eq!(layout.max_lanes, 1);
    }

    #[test]
    fn equal_timestamps_tie_break_on_commit_id() {
        let layout = compute_layout(vec![commit("b", &[], 10), commit("a", &[], 10)]);
        assert_eq!(node(&layout, "a").row, 0);
        assert_eq!(node(&layout, "b").row, 1);
        assert_eq!(layout.max_lanes, 1);
    }

    #[test]
    fn duplicate_and_self_parents_are_ignored() {
        let layout = compute_layout(vec![
            commit("m", &["a", "a", "m"], 20),
            commit("a", &[], 10),
        ]);
        assert_eq!(layout.edges.len(), 1);
        assert!(is_straight(edge(&layout, "m", "a")));
        assert_eq!(layout.max_lanes, 1);
    }
}
