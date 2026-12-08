//! Synthetic records, markings and requesters. Nothing here is a real marking scheme.

/// Ordered sensitivity levels. A requester may read a record when clearance >= level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Unclassified,
    Secret,
    TopSecret,
}

/// A coalition tag, such as a releasability group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coalition(pub u8);

/// Who a record may be released to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Release {
    Any,
    Only(Vec<Coalition>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Air,
    Sea,
    Space,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: u32,
    pub kind: Kind,
    pub level: Level,
    pub release: Release,
}

/// The attributes a node checks. The node never asks the planner to decide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Principal {
    pub name: String,
    pub clearance: Level,
    pub coalition: Coalition,
}

/// Attribute-based decision, made at the node that holds the record.
pub fn may_read(who: &Principal, rec: &Record) -> bool {
    let level_ok = who.clearance >= rec.level;
    let release_ok = match &rec.release {
        Release::Any => true,
        Release::Only(list) => list.contains(&who.coalition),
    };
    level_ok && release_ok
}



