# Runtime Tracing Rule

Runtime tracing for MVP is exclusively via:
- Node.js V8 Inspector Protocol
- Event types: function call, return, exception, async events

Trace log format:
- Chronological array of events (JSON)
- Includes timestamps, args, return values

Runtime tracing MUST NOT alter the user’s code.
No code instrumentation, no AST rewriting, no proxy injection.
