# ADR 0009: check addressing end to end
Status: accepted for the experiment.
Decision: a pre-flight check builds a frame with the ground configuration and accepts it with the flight one.
Why: types catch a mixed-up or oversized value, not a well-formed wrong one.
Cost: needs both configurations in one place; a single shared mission database would be better still.
