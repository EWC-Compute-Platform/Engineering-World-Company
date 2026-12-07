# ADR 0001: standard library only
Status: accepted for the experiment.
Decision: no third-party crates in 0.1.
Why: a reader can build offline and audit every line; the supply chain is the compiler.
Cost: hand-written argument parsing and errors; no structured (JSON) output yet.
