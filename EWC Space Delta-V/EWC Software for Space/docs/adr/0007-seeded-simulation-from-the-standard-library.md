# ADR 0007: seeded simulation from the standard library
Status: accepted for the experiment.
Decision: a small SplitMix64 generator drives the scenario and the Monte Carlo, in the standard library only.
Why: results repeat exactly on every platform, and a Python port can reproduce them number for number.
Cost: a hand-written generator is less trusted than a reviewed crate, and its statistics are adequate for an illustration only.
