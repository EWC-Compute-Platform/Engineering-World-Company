//! Fan-out, deadline and accounting.
use crate::model::Principal;
use crate::node::{Hit, Node, NodeId, Query};
use crate::topology::Graph;
use crate::units::Millis;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Routing {
    /// Only the requester's own link to each node.
    Direct,
    /// Any surviving path, including through other nodes.
    Mesh,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Answered { rtt: Millis },
    TimedOut { rtt: Millis },
    Unreachable,
}

#[derive(Debug)]
pub struct Answer {
    pub hits: Vec<Hit>,
    pub status: Vec<(NodeId, Status)>,
}

impl Answer {
    pub fn answered(&self) -> usize {
        self.status.iter().filter(|(_, s)| matches!(s, Status::Answered { .. })).count()
    }
    /// Share of nodes that answered before the deadline.
    pub fn coverage(&self) -> f64 {
        self.answered() as f64 / self.status.len() as f64
    }
    pub fn complete(&self) -> bool {
        self.answered() == self.status.len()
    }
}

/// Runs `q` as `who` against every node. A node answers when the round trip plus its local
/// query time fits inside `deadline`. The result always carries one status per node.
pub fn execute(
    nodes: &[Node],
    graph: &Graph,
    up: &[bool],
    routing: Routing,
    who: &Principal,
    q: &Query,
    deadline: Millis,
) -> Answer {
    assert_eq!(nodes.len(), graph.nodes);
    let one_way = match routing {
        Routing::Direct => graph.direct_latency(up),
        Routing::Mesh => graph.mesh_latency(up),
    };
    let mut hits = Vec::new();
    let mut status = Vec::with_capacity(nodes.len());
    for (node, lat) in nodes.iter().zip(one_way) {
        let s = match lat {
            None => Status::Unreachable,
            Some(l) => {
                let rtt = l.round_trip() + node.query_cost;
                if rtt <= deadline {
                    hits.extend(node.answer(who, q));
                    Status::Answered { rtt }
                } else {
                    Status::TimedOut { rtt }
                }
            }
        };
        status.push((node.id, s));
    }
    Answer { hits, status }
}


