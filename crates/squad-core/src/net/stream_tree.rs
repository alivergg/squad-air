use squad_proto::PeerId;
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

pub const DIRECT_STREAM_FANOUT: usize = 2;
pub const RELAY_NODE_FANOUT: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSubscriberNode {
    pub peer_id: PeerId,
    pub rtt_ms: u32,
    pub is_direct_p2p: bool,
    pub is_server_relayed: bool,
    pub supports_stream_relay: bool,
    pub can_be_relay_node: bool,
    pub prefer_direct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StreamRelayTree {
    pub origin_peer_id: PeerId,
    pub direct_children: Vec<PeerId>,
    pub parent_of: HashMap<PeerId, PeerId>,
    pub children_of: HashMap<PeerId, Vec<PeerId>>,
    pub direct_viewers: usize,
    pub relayed_viewers: usize,
}

impl StreamRelayTree {
    pub fn children_for(&self, peer_id: PeerId) -> &[PeerId] {
        self.children_of
            .get(&peer_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn parent_for(&self, peer_id: PeerId) -> Option<PeerId> {
        self.parent_of.get(&peer_id).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StreamRelayTelemetry {
    pub is_sharing: bool,
    pub direct_viewers: usize,
    pub relayed_viewers: usize,
    pub effective_bitrate_bps: u32,
    pub is_auto_bitrate: bool,
    pub is_relaying_for_peer: bool,
    pub relay_forward_children: usize,
    pub watched_relay_parent: Option<PeerId>,
}

impl StreamRelayTelemetry {
    pub fn total_viewers(&self) -> usize {
        self.direct_viewers + self.relayed_viewers
    }
}

#[inline]
fn effective_rtt(rtt_ms: u32) -> u32 {
    if rtt_ms == 0 {
        u32::MAX / 2
    } else {
        rtt_ms
    }
}

pub fn compute_stream_relay_tree(
    origin_peer_id: PeerId,
    subscribers: &[StreamSubscriberNode],
) -> StreamRelayTree {
    let mut tree = StreamRelayTree {
        origin_peer_id,
        ..Default::default()
    };

    let mut seen = HashSet::with_capacity(subscribers.len());
    let mut eligible: Vec<StreamSubscriberNode> = Vec::with_capacity(subscribers.len());
    for &node in subscribers {
        if node.peer_id == 0
            || node.peer_id == origin_peer_id
            || node.is_server_relayed
            || !seen.insert(node.peer_id)
        {
            continue;
        }
        eligible.push(node);
    }

    if eligible.is_empty() {
        return tree;
    }

    eligible.sort_by_key(|n| (effective_rtt(n.rtt_ms), n.peer_id));

    if eligible.len() <= DIRECT_STREAM_FANOUT {
        for node in eligible {
            tree.direct_children.push(node.peer_id);
            tree.parent_of.insert(node.peer_id, origin_peer_id);
        }
        tree.direct_viewers = tree.direct_children.len();
        tree.relayed_viewers = 0;
        return tree;
    }

    let mut must_direct: Vec<StreamSubscriberNode> = Vec::new();
    let mut relay_candidates: Vec<StreamSubscriberNode> = Vec::new();
    let mut leaf_candidates: Vec<StreamSubscriberNode> = Vec::new();

    for node in eligible {
        if !node.supports_stream_relay || node.prefer_direct {
            must_direct.push(node);
        } else if node.can_be_relay_node && node.is_direct_p2p {
            relay_candidates.push(node);
        } else {
            leaf_candidates.push(node);
        }
    }

    for node in &must_direct {
        tree.direct_children.push(node.peer_id);
        tree.parent_of.insert(node.peer_id, origin_peer_id);
    }

    let remaining_total = relay_candidates.len() + leaf_candidates.len();
    if remaining_total == 0 {
        tree.direct_viewers = tree.direct_children.len();
        tree.relayed_viewers = 0;
        return tree;
    }

    let root_relay_slots = DIRECT_STREAM_FANOUT
        .saturating_sub(must_direct.len())
        .max(1);

    // FIFO queue of `(peer_id, depth, remaining_slots)` for balanced BFS placement.
    let mut available_relays: VecDeque<(PeerId, usize, usize)> = VecDeque::new();
    let mut relay_iter = relay_candidates.into_iter();
    let mut leaf_iter = leaf_candidates.into_iter();

    let mut root_filled = 0usize;
    while root_filled < root_relay_slots {
        if let Some(node) = relay_iter.next() {
            tree.direct_children.push(node.peer_id);
            tree.parent_of.insert(node.peer_id, origin_peer_id);
            available_relays.push_back((node.peer_id, 1, RELAY_NODE_FANOUT));
            root_filled += 1;
        } else if let Some(node) = leaf_iter.next() {
            tree.direct_children.push(node.peer_id);
            tree.parent_of.insert(node.peer_id, origin_peer_id);
            root_filled += 1;
        } else {
            break;
        }
    }

    // Place remaining relay-capable nodes first so they expand tree capacity, then leaves.
    let attach_order: Vec<(StreamSubscriberNode, bool)> = relay_iter
        .map(|n| (n, true))
        .chain(leaf_iter.map(|n| (n, false)))
        .collect();

    for (node, can_relay_further) in attach_order {
        let best_idx = available_relays
            .iter()
            .enumerate()
            .filter(|(_, &(_, _, rem))| rem > 0)
            .min_by_key(|&(idx, &(_, depth, rem))| {
                let assigned = RELAY_NODE_FANOUT.saturating_sub(rem);
                (depth, assigned, idx)
            })
            .map(|(idx, _)| idx);

        if let Some(idx) = best_idx {
            let (parent_id, parent_depth, rem) = available_relays[idx];
            if rem <= 1 {
                available_relays.remove(idx);
            } else {
                available_relays[idx].2 = rem - 1;
            }
            tree.parent_of.insert(node.peer_id, parent_id);
            tree.children_of
                .entry(parent_id)
                .or_default()
                .push(node.peer_id);
            if can_relay_further {
                available_relays.push_back((node.peer_id, parent_depth + 1, RELAY_NODE_FANOUT));
            }
        } else {
            // No relay capacity left (e.g., all mobile viewers): attach directly to streamer.
            tree.direct_children.push(node.peer_id);
            tree.parent_of.insert(node.peer_id, origin_peer_id);
        }
    }

    tree.direct_viewers = tree.direct_children.len();
    tree.relayed_viewers = tree.parent_of.len().saturating_sub(tree.direct_viewers);
    tree
}

#[derive(Debug, Clone)]
pub struct AutoBitrateController {
    base_bps: u32,
    min_bps: u32,
    current_bps: u32,
    pli_timestamps: VecDeque<Instant>,
    drop_timestamps: VecDeque<Instant>,
    last_decrease_at: Option<Instant>,
    last_increase_at: Instant,
    grace_until: Instant,
}

impl AutoBitrateController {
    pub fn new(base_bps: u32, now: Instant) -> Self {
        let clamped_base = base_bps.max(2_500_000);
        let min_bps = (clamped_base / 3).max(2_500_000).min(clamped_base);
        Self {
            base_bps: clamped_base,
            min_bps,
            current_bps: clamped_base,
            pli_timestamps: VecDeque::new(),
            drop_timestamps: VecDeque::new(),
            last_decrease_at: None,
            last_increase_at: now,
            grace_until: now + Duration::from_millis(1500),
        }
    }

    pub fn current_bps(&self) -> u32 {
        self.current_bps
    }

    pub fn note_topology_change(&mut self, now: Instant) {
        self.grace_until = now + Duration::from_millis(1500);
        self.pli_timestamps.clear();
    }

    pub fn on_pli(&mut self, now: Instant) -> Option<u32> {
        if now < self.grace_until {
            return None;
        }
        Self::prune_old(&mut self.pli_timestamps, now, Duration::from_secs(2));
        self.pli_timestamps.push_back(now);
        if self.pli_timestamps.len() >= 2 {
            self.pli_timestamps.clear();
            return self.try_decrease(now, 80);
        }
        None
    }

    pub fn on_tx_drop(&mut self, now: Instant) -> Option<u32> {
        Self::prune_old(&mut self.drop_timestamps, now, Duration::from_secs(2));
        self.drop_timestamps.push_back(now);
        if self.drop_timestamps.len() >= 3 {
            self.drop_timestamps.clear();
            return self.try_decrease(now, 85);
        }
        None
    }

    pub fn on_tick(&mut self, now: Instant) -> Option<u32> {
        Self::prune_old(&mut self.pli_timestamps, now, Duration::from_secs(2));
        Self::prune_old(&mut self.drop_timestamps, now, Duration::from_secs(2));
        if self.current_bps >= self.base_bps {
            return None;
        }
        if !self.pli_timestamps.is_empty() || !self.drop_timestamps.is_empty() {
            return None;
        }
        if self
            .last_decrease_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(3))
        {
            return None;
        }
        if now.duration_since(self.last_increase_at) < Duration::from_secs(3) {
            return None;
        }
        let step = (self.base_bps / 10).max(500_000);
        let next = self.current_bps.saturating_add(step).min(self.base_bps);
        self.last_increase_at = now;
        if next != self.current_bps {
            self.current_bps = next;
            Some(next)
        } else {
            None
        }
    }

    fn try_decrease(&mut self, now: Instant, pct: u32) -> Option<u32> {
        if self
            .last_decrease_at
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(2))
        {
            return None;
        }
        let next = ((u64::from(self.current_bps) * u64::from(pct)) / 100) as u32;
        let clamped = next.max(self.min_bps);
        self.last_decrease_at = Some(now);
        self.last_increase_at = now;
        if clamped != self.current_bps {
            self.current_bps = clamped;
            Some(clamped)
        } else {
            None
        }
    }

    fn prune_old(q: &mut VecDeque<Instant>, now: Instant, window: Duration) {
        while let Some(&front) = q.front() {
            if now.duration_since(front) > window {
                q.pop_front();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desktop_node(peer_id: PeerId, rtt_ms: u32) -> StreamSubscriberNode {
        StreamSubscriberNode {
            peer_id,
            rtt_ms,
            is_direct_p2p: true,
            is_server_relayed: false,
            supports_stream_relay: true,
            can_be_relay_node: true,
            prefer_direct: false,
        }
    }

    fn mobile_node(peer_id: PeerId, rtt_ms: u32) -> StreamSubscriberNode {
        StreamSubscriberNode {
            peer_id,
            rtt_ms,
            is_direct_p2p: true,
            is_server_relayed: false,
            supports_stream_relay: true,
            can_be_relay_node: false,
            prefer_direct: false,
        }
    }

    fn legacy_node(peer_id: PeerId, rtt_ms: u32) -> StreamSubscriberNode {
        StreamSubscriberNode {
            peer_id,
            rtt_ms,
            is_direct_p2p: true,
            is_server_relayed: false,
            supports_stream_relay: false,
            can_be_relay_node: false,
            prefer_direct: false,
        }
    }

    fn assert_tree_valid_and_cycle_free(tree: &StreamRelayTree, expected_peers: &[PeerId]) {
        assert_eq!(tree.parent_of.len(), expected_peers.len());
        assert_eq!(
            tree.direct_viewers + tree.relayed_viewers,
            expected_peers.len()
        );
        for &pid in expected_peers {
            let mut cur = pid;
            let mut visited = HashSet::new();
            let mut hops = 0usize;
            while cur != tree.origin_peer_id {
                assert!(visited.insert(cur), "cycle detected at peer {cur}");
                cur = *tree
                    .parent_of
                    .get(&cur)
                    .expect("every subscriber must trace back to origin");
                hops += 1;
                assert!(hops <= expected_peers.len() + 1);
            }
        }
    }

    #[test]
    fn test_direct_fanout_for_one_and_two_viewers() {
        let t1 = compute_stream_relay_tree(1, &[desktop_node(2, 15)]);
        assert_eq!(t1.direct_children, vec![2]);
        assert_eq!(t1.direct_viewers, 1);
        assert_eq!(t1.relayed_viewers, 0);
        assert!(t1.children_of.is_empty());

        let t2 = compute_stream_relay_tree(1, &[desktop_node(2, 30), desktop_node(3, 10)]);
        assert_eq!(t2.direct_children, vec![3, 2]);
        assert_eq!(t2.direct_viewers, 2);
        assert_eq!(t2.relayed_viewers, 0);
        assert!(t2.children_of.is_empty());
        assert_tree_valid_and_cycle_free(&t2, &[2, 3]);
    }

    #[test]
    fn test_balanced_tree_for_3_4_6_9_desktop_viewers() {
        for count in [3usize, 4, 6, 9] {
            let nodes: Vec<StreamSubscriberNode> = (0..count)
                .map(|i| desktop_node((i + 2) as PeerId, 10 + (i as u32) * 5))
                .collect();
            let expected: Vec<PeerId> = nodes.iter().map(|n| n.peer_id).collect();
            let tree = compute_stream_relay_tree(1, &nodes);

            assert_eq!(tree.direct_children.len(), DIRECT_STREAM_FANOUT);
            assert_eq!(tree.direct_viewers, DIRECT_STREAM_FANOUT);
            assert_eq!(tree.relayed_viewers, count - DIRECT_STREAM_FANOUT);
            for (relay_id, children) in &tree.children_of {
                assert!(
                    children.len() <= RELAY_NODE_FANOUT,
                    "relay {relay_id} exceeded fanout: {children:?}"
                );
            }
            assert_tree_valid_and_cycle_free(&tree, &expected);

            if count == 4 {
                assert_eq!(tree.children_for(2).len(), 1);
                assert_eq!(tree.children_for(3).len(), 1);
            }
            if count == 6 {
                assert_eq!(tree.children_for(2).len(), 2);
                assert_eq!(tree.children_for(3).len(), 2);
            }
        }
    }

    #[test]
    fn test_mobile_viewers_are_leaves_only_and_never_relays() {
        let nodes = vec![
            desktop_node(2, 12),
            desktop_node(3, 18),
            mobile_node(4, 5),
            mobile_node(5, 6),
            mobile_node(6, 7),
        ];
        let tree = compute_stream_relay_tree(1, &nodes);
        assert_eq!(tree.direct_children, vec![2, 3]);
        assert!(!tree.children_of.contains_key(&4));
        assert!(!tree.children_of.contains_key(&5));
        assert!(!tree.children_of.contains_key(&6));
        assert_tree_valid_and_cycle_free(&tree, &[2, 3, 4, 5, 6]);

        // If ALL viewers are mobile (zero relay-capable desktops), none may be dropped.
        let all_mobile = vec![mobile_node(2, 10), mobile_node(3, 20), mobile_node(4, 30)];
        let fallback = compute_stream_relay_tree(1, &all_mobile);
        assert_eq!(fallback.direct_viewers, 3);
        assert_eq!(fallback.relayed_viewers, 0);
        assert!(fallback.children_of.is_empty());
        assert_tree_valid_and_cycle_free(&fallback, &[2, 3, 4]);
    }

    #[test]
    fn test_legacy_viewers_always_direct_and_server_relayed_excluded() {
        let mut srv_relayed = desktop_node(7, 5);
        srv_relayed.is_server_relayed = true;

        let nodes = vec![
            legacy_node(2, 50),
            desktop_node(3, 10),
            desktop_node(4, 20),
            desktop_node(5, 30),
            srv_relayed,
        ];
        let tree = compute_stream_relay_tree(1, &nodes);
        assert_eq!(tree.parent_for(2), Some(1));
        assert!(tree.direct_children.contains(&2));
        assert!(!tree.parent_of.contains_key(&7));
        assert!(!tree.children_of.contains_key(&2));
        // Streamer keeps direct fanout bounded: legacy #2 + 1 relay root #3 = 2 direct sends.
        assert_eq!(tree.direct_children, vec![2, 3]);
        assert_eq!(tree.children_for(3), &[4, 5]);
        assert_tree_valid_and_cycle_free(&tree, &[2, 3, 4, 5]);
    }

    #[test]
    fn test_relay_disconnect_failover_and_prefer_direct_fallback() {
        let nodes = vec![
            desktop_node(2, 10),
            desktop_node(3, 15),
            desktop_node(4, 25),
            desktop_node(5, 30),
        ];
        let before = compute_stream_relay_tree(1, &nodes);
        assert_eq!(before.parent_for(4), Some(2));

        // Relay #2 disconnects -> #4 and #5 immediately re-attach without stranding.
        let after_disconnect = compute_stream_relay_tree(1, &nodes[1..]);
        assert_eq!(after_disconnect.direct_children, vec![3, 4]);
        assert_eq!(after_disconnect.parent_for(5), Some(3));
        assert_tree_valid_and_cycle_free(&after_disconnect, &[3, 4, 5]);

        // Viewer #4 signals prefer_direct due to silent relay parent -> promoted direct.
        let mut with_fallback = nodes.clone();
        with_fallback[2].prefer_direct = true;
        let rerouted = compute_stream_relay_tree(1, &with_fallback);
        assert_eq!(rerouted.parent_for(4), Some(1));
        assert!(rerouted.direct_children.contains(&4));
        assert_tree_valid_and_cycle_free(&rerouted, &[2, 3, 4, 5]);
    }

    #[test]
    fn test_auto_bitrate_aimd_controller() {
        let t0 = Instant::now();
        let mut ctrl = AutoBitrateController::new(20_000_000, t0);
        assert_eq!(ctrl.current_bps(), 20_000_000);

        // PLIs during initial grace period are ignored.
        assert_eq!(ctrl.on_pli(t0 + Duration::from_millis(200)), None);
        assert_eq!(ctrl.on_pli(t0 + Duration::from_millis(500)), None);

        // Two PLIs within 2s after grace trigger 20% multiplicative decrease.
        let t1 = t0 + Duration::from_secs(2);
        assert_eq!(ctrl.on_pli(t1), None);
        let reduced = ctrl.on_pli(t1 + Duration::from_millis(300));
        assert_eq!(reduced, Some(16_000_000));

        // Healthy interval >= 3s triggers additive recovery (+2 Mbps).
        assert_eq!(ctrl.on_tick(t1 + Duration::from_secs(2)), None);
        let recovered = ctrl.on_tick(t1 + Duration::from_secs(4));
        assert_eq!(recovered, Some(18_000_000));
        let full = ctrl.on_tick(t1 + Duration::from_secs(8));
        assert_eq!(full, Some(20_000_000));
    }
}
