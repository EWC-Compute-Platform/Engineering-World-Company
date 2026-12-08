//! meshquery: a federated query planner over synthetic data.
//!
//! Data stays at the node that holds it. Each node decides from the requester's attributes
//! what may leave. The planner fans a query out, waits until a deadline and reports, for
//! every node, whether it answered, timed out or could not be reached.
pub mod model;
pub mod node;
pub mod planner;
pub mod sim;
pub mod topology;
pub mod units;
