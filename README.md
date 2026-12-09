# ECO Telecom Workload Scheduler

A deterministic Rust planner for telecom maintenance and network-change jobs. It fits priority-ordered work into approved maintenance windows while preventing simultaneous changes to shared network elements.

## Features

- Defines maintenance windows with allowed time ranges and network elements.
- Schedules maintenance and network-change jobs at the earliest available minute in their selected window.
- Gives higher-priority jobs first claim on conflicting network elements; ties are broken by job ID.
- Allows concurrent work on disjoint network elements.
- Defers work when it cannot fit and rejects invalid windows, references, or element assignments.

Times are integer minutes from the service-day origin. Each job is assigned to one named window and occupies its listed elements for its full duration.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Library entry point

Provide maintenance windows and jobs to:

```rust
let result = eco_telecom_workload_scheduler::plan(&windows, &jobs)?;
```

The plan returns scheduled intervals and typed deferrals. See [`docs/architecture.md`](docs/architecture.md) and the [project page](https://simoouahbighalinoa.github.io/eco-telecom-workload-scheduler/).
