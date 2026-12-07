# EWC Software for Space (experimental)

Companion repository to EWC Space Delta-V, Engineering World Company.
First component: `linkbudget`, an optical link budget library and command-line tool in Rust.

    cargo test
    cargo run --release -- geometry
    cargo run --release -- air
    cargo run --release -- isl --range-km 4000 --rate-gbps 10
    cargo run --release -- curve air --from-km 50 --to-km 500 --steps 9

No third-party dependencies. Read `docs/limitations.md` before using any number.
Status: experimental. Licensed under the Apache License 2.0; see `LICENSE`.
