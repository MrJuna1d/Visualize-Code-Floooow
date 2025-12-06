# Code Dataflow Visualizer — Cursor Project Overview

## Project Overview

The **Code Dataflow Visualizer** is a tool designed to help developers understand **how data flows through their code**. It combines **static code analysis** with **runtime tracing** to produce a **dynamic, interactive visualization** of a program's execution, showing:

- Which functions were called  
- The order of execution  
- How data moves between functions  
- Transformations of variables and objects  
- Branching decisions and execution paths  

The visualizer allows developers to **debug, analyze, and optimize** their code by giving a live or replayable **dataflow graph** within the editor.

---

## Goals

1. **Static Analysis**  
   - Parse user code into ASTs using Tree-sitter  
   - Extract functions, parameters, return types, call expressions, and module relationships  
   - Build a **static call graph** representing all possible execution paths

2. **Runtime Tracing**  
   - Observe actual program execution using Node.js V8 Inspector (for MVP JS/TS)  
   - Record function calls, returns, arguments, return values, and mutations  
   - Save the events as a **trace log** for later replay

3. **Backend Processing (Rust)**  
   - Merge static and dynamic information into a **unified execution graph**  
   - Track dataflow across functions and modules  
   - Provide normalized data and timeline to the frontend

4. **Frontend Visualization**  
   - Render the execution graph in an interactive editor panel (VS Code / Cursor UI)  
   - Animate function calls, data movement, and variable transformations  
   - Provide timeline controls for step-by-step replay

5. **Future Language Support**  
   - Extend runtime tracing and AST parsing to Python, TypeScript, C#, and other languages  
   - Maintain a consistent static + runtime + visualization model for all languages

---

## How It Works

User Code (Folder)
│
▼
Tree-sitter Parser → Static Call Graph
│
▼
Runtime Trace Collector (V8 Inspector)
│
▼
Trace Log (JSON)
│
▼
Rust Backend merges:

Static Graph

Runtime Trace
→ Execution Graph + Timeline
│
▼
Frontend Visualizer:

Animated replay

Highlight functions

Display data before/after transformations


- **Static Graph** = possible calls and relationships  
- **Runtime Trace** = actual calls and data  
- **Execution Graph** = merged view showing real flow of data and functions  

---

## Key Features

- Live tracking or post-run visualization of code execution  
- Function call highlighting with argument and return value inspection  
- Animated dataflow along function edges  
- Timeline slider with forward/backward replay  
- Modular architecture supporting multiple programming languages in the future  

---

## Project Rules (Summary)

- Static analysis is done only via Tree-sitter  
- Runtime tracing does NOT alter user code (no instrumentation)  
- Backend (Rust) handles merging of graphs and trace processing  
- Frontend handles all visualization and UI interactions  
- Each subsystem is isolated: Static Analysis ≠ Runtime Tracing ≠ Backend ≠ Frontend  

---

## Objective

The project aims to create a **developer-first, interactive dataflow debugger** that shows **how inputs transform into outputs** across functions and modules. This tool is meant to give developers **clarity, insight, and debugging power** without intrusive instrumentation or modifications to the original code.

