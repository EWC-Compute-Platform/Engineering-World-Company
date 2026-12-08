# ADR 0006: partial answers state their coverage
Status: accepted for the experiment.
Decision: every answer carries one status per node and a coverage share. Late replies are excluded and reported.
Why: under a deadline a missing node is normal. A caller must not mistake a partial answer for a complete one.
Cost: callers handle partial results. A wait-for-all mode would need its own requirement.
