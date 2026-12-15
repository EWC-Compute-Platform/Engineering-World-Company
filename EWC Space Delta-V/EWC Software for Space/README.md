# EWC Software for Space (experimental)

Companion repository to EWC Space Delta-V, Engineering World Company.
Three components so far, each a Rust crate in one workspace:

- `linkbudget`: an optical link budget library and command-line tool (Part I of Issue 031).
- `meshquery`: a federated query planner over synthetic data (Part II of Issue 031).
- `flightguard`: design search, telecommand addressing and a run-time safety monitor (Part II of Issue 032).

Run all tests from this folder:

    cargo test

Run each tool by naming its crate:

    cargo run --release -p linkbudget -- geometry
    cargo run --release -p linkbudget -- air
    cargo run --release -p linkbudget -- isl --range-km 4000 --rate-gbps 10
    cargo run --release -p linkbudget -- curve air --from-km 50 --to-km 500 --steps 9

    cargo run --release -p meshquery -- demo
    cargo run --release -p meshquery -- scenario
    cargo run --release -p meshquery -- curve-failure --deadline-ms 1000 --steps 9
    cargo run --release -p meshquery -- curve-deadline --p 0.3 --from-ms 200 --to-ms 1600 --steps 7

    cargo run --release -p flightguard -- design
    cargo run --release -p flightguard -- command
    cargo run --release -p flightguard -- monitor

Notebooks (Python, for Google Colab) sit in the `Issue 31` folder next to this one. Part I: `EWC_SpaceDeltaV_Issue031a_LinkBudget.ipynb`, an independent Python implementation of `linkbudget` that checks its numbers against the Rust output. Part II: `EWC_SpaceDeltaV_Issue031b_Calculations_and_Meshquery.ipynb`, the Part II physics calculations, a record-level Python port of `meshquery` that reproduces the Rust output, and the calculated figures.

No third-party dependencies. Read `docs/limitations.md` before using any number.
Status: experimental. Licensed under the Apache License 2.0; see `LICENSE`.

