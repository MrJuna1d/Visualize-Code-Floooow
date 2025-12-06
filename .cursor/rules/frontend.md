# Frontend Rule

Frontend is a panel inside the editor (VS Code extension / Cursor UI)
and must:

- Render the graph
- Animate the execution timeline
- Highlight functions as they run
- Display args/returns in an inspector panel
- Provide timeline controls (step, play, pause)

Frontend communicates with backend through WebSocket message protocol.

No heavy frameworks (no Next.js, Remix, etc.).  
Pure panel app with React + Typescript.
