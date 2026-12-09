# Architecture

The crate treats scheduling as a deterministic interval-allocation problem over named network elements.

## Domain model

- **MaintenanceWindow** defines an inclusive start, exclusive end, and set of network elements on which work is approved.
- **NetworkJob** describes maintenance or a network change, its priority, requested start, duration, target window, and affected elements.
- **Plan** separates start-time-ordered `ScheduledJob` intervals from `DeferredJob` records.

## Planning flow

1. Validate window ranges and unique IDs; validate every job's window, duration, element set, and time arithmetic.
2. Sort jobs by descending priority and then lexical ID so equal-priority runs are repeatable.
3. Begin at the later of a job's requested start and its maintenance-window start.
4. If any target element is in use, advance to the earliest conflicting interval end and check again.
5. Accept the first interval that fits completely inside the selected window; otherwise defer with `NoWindowTime`.

Intervals are half-open `[start, end)`: jobs on the same element can begin when the preceding job ends. Jobs with no common network elements can overlap, including when they are in the same window. Conflicts are global across windows so overlapping approvals cannot schedule simultaneous changes to a shared element.

## Scope and guarantees

This planner does not perform device configuration, approval, or rollback. Callers remain responsible for supplying authoritative maintenance windows and element inventories. Invalid input returns a typed `ScheduleError`; valid work that cannot fit is preserved in the plan's deferred list.

## Validation

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```
