# ADR 0008: search by Pareto fronts
Status: accepted for the experiment.
Decision: combine one subsystem at a time and keep only partial designs that none other beats on mass and load.
Why: exact, deterministic and fast with two budgets. A first branch-and-bound version ran too long on 12 by 25 options.
Cost: each added budget widens the front, so this does not carry over unchanged to many constraints.
