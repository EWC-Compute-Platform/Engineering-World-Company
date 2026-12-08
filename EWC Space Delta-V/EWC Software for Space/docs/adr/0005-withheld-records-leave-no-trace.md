# ADR 0005: withheld records leave no trace
Status: accepted for the experiment.
Decision: a reply carries hits only, with no count and no list of what was withheld.
Why: a count tells a requester that something exists above their level.
Cost: an operator cannot see from the reply why an answer is smaller than expected. Audit has to happen at the node.
