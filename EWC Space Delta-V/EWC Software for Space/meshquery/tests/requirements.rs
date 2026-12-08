//! One test group per requirement in docs/requirements.md (MQ-001 .. MQ-008).
use meshquery::model::*;
use meshquery::node::*;
use meshquery::planner::*;
use meshquery::sim::*;
use meshquery::topology::*;
use meshquery::units::Millis;

fn rec(id: u32, kind: Kind, level: Level, release: Release) -> Record {
    Record { id, kind, level, release }
}
fn who(level: Level, c: u8) -> Principal {
    Principal { name: "t".into(), clearance: level, coalition: Coalition(c) }
}
/// Two data nodes (0, 1); requester is index 2. Links: R-0, R-1, 0-1.
fn tiny(l_r0: f64, l_r1: f64, l_01: f64) -> Graph {
    Graph {
        nodes: 2,
        links: vec![
            Link { a: 2, b: 0, latency: Millis(l_r0) },
            Link { a: 2, b: 1, latency: Millis(l_r1) },
            Link { a: 0, b: 1, latency: Millis(l_01) },
        ],
    }
}
fn two_nodes(cost: f64) -> Vec<Node> {
    let r = |id| rec(id, Kind::Air, Level::Unclassified, Release::Any);
    vec![
        Node::new(NodeId(0), Millis(cost), vec![r(1), r(2)]),
        Node::new(NodeId(1), Millis(cost), vec![r(3)]),
    ]
}
const ANY: Query = Query { kind: None };

#[test]
fn mq001_only_permitted_matching_records_leave_a_node() {
    let records = vec![
        rec(1, Kind::Air, Level::Unclassified, Release::Any),
        rec(2, Kind::Sea, Level::Unclassified, Release::Any),
        rec(3, Kind::Air, Level::Secret, Release::Any),
        rec(4, Kind::Air, Level::Unclassified, Release::Only(vec![Coalition(5)])),
    ];
    let node = Node::new(NodeId(0), Millis(1.0), records);
    let hits = node.answer(&who(Level::Unclassified, 0), &Query { kind: Some(Kind::Air) });
    let ids: Vec<u32> = hits.iter().map(|h| h.record).collect();
    assert_eq!(ids, vec![1]);
}

#[test]
fn mq002_denial_returns_nothing_and_no_count() {
    let secret = |id| rec(id, Kind::Air, Level::TopSecret, Release::Any);
    let few = Node::new(NodeId(0), Millis(1.0), vec![secret(1)]);
    let many = Node::new(NodeId(0), Millis(1.0), (1..=50).map(secret).collect());
    let low = who(Level::Unclassified, 0);
    assert!(few.answer(&low, &ANY).is_empty());
    // A requester cannot tell a node with 1 withheld record from one with 50.
    assert_eq!(few.answer(&low, &ANY), many.answer(&low, &ANY));
}

#[test]
fn mq002_release_list_is_checked_at_the_node() {
    let r = rec(1, Kind::Space, Level::Unclassified, Release::Only(vec![Coalition(2)]));
    assert!(may_read(&who(Level::Unclassified, 2), &r));
    assert!(!may_read(&who(Level::TopSecret, 1), &r));
}

#[test]
fn mq003_deadline_is_inclusive_and_late_nodes_return_nothing() {
    let nodes = two_nodes(10.0);
    let g = tiny(100.0, 300.0, 50.0);
    let up = vec![true; 3];
    // Direct round trips: node 0 = 210 ms, node 1 = 610 ms.
    let a = execute(&nodes, &g, &up, Routing::Direct, &who(Level::Secret, 0), &ANY, Millis(210.0));
    assert!(matches!(a.status[0].1, Status::Answered { .. }));
    assert!(matches!(a.status[1].1, Status::TimedOut { .. }));
    assert!(a.hits.iter().all(|h| h.node == NodeId(0)));
    let b = execute(&nodes, &g, &up, Routing::Direct, &who(Level::Secret, 0), &ANY, Millis(209.9));
    assert!(matches!(b.status[0].1, Status::TimedOut { .. }));
}

#[test]
fn mq004_every_node_has_exactly_one_status() {
    let s = scenario(31, 13);
    let mut rng = Rng::new(5);
    for _ in 0..200 {
        let up: Vec<bool> = s.graph.links.iter().map(|_| rng.unit() > 0.4).collect();
        let a = execute(&s.nodes, &s.graph, &up, Routing::Mesh, &reference_principal(), &ANY, Millis(800.0));
        assert_eq!(a.status.len(), 13);
        let (mut ok, mut late, mut gone) = (0, 0, 0);
        for (_, st) in &a.status {
            match st {
                Status::Answered { .. } => ok += 1,
                Status::TimedOut { .. } => late += 1,
                Status::Unreachable => gone += 1,
            }
        }
        assert_eq!(ok + late + gone, 13);
        assert_eq!(ok, a.answered());
    }
}

#[test]
fn mq005_mesh_routes_around_a_failed_direct_link() {
    let nodes = two_nodes(10.0);
    let g = tiny(100.0, 300.0, 50.0);
    let up = vec![false, true, true]; // R-0 down
    let w = who(Level::Secret, 0);
    let d = execute(&nodes, &g, &up, Routing::Direct, &w, &ANY, Millis(2000.0));
    assert_eq!(d.status[0].1, Status::Unreachable);
    let m = execute(&nodes, &g, &up, Routing::Mesh, &w, &ANY, Millis(2000.0));
    // Path R -> 1 -> 0 = 300 + 50 = 350 ms one way; round trip 700 + 10.
    assert_eq!(m.status[0].1, Status::Answered { rtt: Millis(710.0) });
}

#[test]
fn mq005_total_disconnection_yields_zero_coverage_and_no_hits() {
    let nodes = two_nodes(10.0);
    let g = tiny(100.0, 300.0, 50.0);
    let up = vec![false; 3];
    let m = execute(&nodes, &g, &up, Routing::Mesh, &who(Level::Secret, 0), &ANY, Millis(5000.0));
    assert_eq!(m.coverage(), 0.0);
    assert!(m.hits.is_empty());
    assert!(!m.complete());
}

#[test]
fn mq006_same_seed_same_result() {
    let a = coverage(&scenario(31, 13), Routing::Mesh, 0.3, Millis(900.0), 300, 7);
    let b = coverage(&scenario(31, 13), Routing::Mesh, 0.3, Millis(900.0), 300, 7);
    assert_eq!(a, b);
}

#[test]
fn mq007_a_partial_answer_says_so() {
    let nodes = two_nodes(10.0);
    let g = tiny(100.0, 300.0, 50.0);
    let a = execute(&nodes, &g, &[true; 3], Routing::Direct, &who(Level::Secret, 0), &ANY, Millis(300.0));
    assert!(!a.complete());
    assert_eq!(a.coverage(), 0.5);
    let full = execute(&nodes, &g, &[true; 3], Routing::Mesh, &who(Level::Secret, 0), &ANY, Millis(5000.0));
    assert!(full.complete());
}

#[test]
fn mq008_simulation_matches_the_closed_form_for_direct_routing() {
    let s = scenario(31, 13);
    for p in [0.1, 0.3, 0.6] {
        let sim = coverage(&s, Routing::Direct, p, Millis(1000.0), 4000, 7);
        let exact = direct_expected(&s, p, Millis(1000.0));
        assert!((sim - exact).abs() < 0.01, "p={p}: {sim} vs {exact}");
    }
}

#[test]
fn mesh_never_covers_less_than_direct_when_links_are_the_same() {
    // Same failure draws for both: Dijkstra over a superset of direct paths.
    let s = scenario(31, 13);
    let mut rng = Rng::new(9);
    for _ in 0..300 {
        let up: Vec<bool> = s.graph.links.iter().map(|_| rng.unit() > 0.3).collect();
        let w = reference_principal();
        let d = execute(&s.nodes, &s.graph, &up, Routing::Direct, &w, &ANY, Millis(1000.0));
        let m = execute(&s.nodes, &s.graph, &up, Routing::Mesh, &w, &ANY, Millis(1000.0));
        assert!(m.answered() >= d.answered());
    }
}
