# Project Constraints

- No code instrumentation inside user files.
- No runtime modification of execution flow.
- No database storage of traces (local JSON only).
- No backend frameworks other than Rust + minimal crates.
- Frontend cannot run backend logic.
- Backend cannot render visuals.
- Tracing and static analysis must remain decoupled.

Keep each subsystem fully isolated:
Static Analysis ≠ Runtime Tracing ≠ Backend Processing ≠ Frontend Visualization
