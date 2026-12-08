//! A data node. Its records are private: the only way out is `answer`.
use crate::model::{may_read, Kind, Principal, Record};
use crate::units::Millis;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(pub usize);

/// What leaves a node: the record identity and kind, not the stored record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub node: NodeId,
    pub record: u32,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub struct Query {
    pub kind: Option<Kind>,
}

pub struct Node {
    pub id: NodeId,
    /// Time the node needs to run the query locally.
    pub query_cost: Millis,
    records: Vec<Record>,
}

impl Node {
    pub fn new(id: NodeId, query_cost: Millis, records: Vec<Record>) -> Node {
        Node { id, query_cost, records }
    }

    /// Runs the query at the node. Records the requester may not read are dropped here.
    /// The reply carries no count of what was dropped.
    pub fn answer(&self, who: &Principal, q: &Query) -> Vec<Hit> {
        self.records
            .iter()
            .filter(|r| may_read(who, r))
            .filter(|r| q.kind.is_none_or(|k| k == r.kind))
            .map(|r| Hit { node: self.id, record: r.id, kind: r.kind })
            .collect()
    }
}


