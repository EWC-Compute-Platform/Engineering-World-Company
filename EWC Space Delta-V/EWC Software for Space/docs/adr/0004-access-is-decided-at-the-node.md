# ADR 0004: access is decided at the node
Status: accepted for the experiment.
Decision: each node checks the requester's attributes against each record and returns only permitted matches.
Why: data stays at its source, and no central policy service becomes a single point of failure.
Cost: every node needs the policy and a way to keep it current. The planner cannot audit a decision it never sees.
