# Code Dataflow Visualizer - Frontend

React + React Flow frontend for visualizing code execution data flow.

## Setup

1. Install dependencies:
```bash
npm install
```

2. Start the development server:
```bash
npm run dev
```

The frontend will run on http://localhost:3000

## Usage

1. Make sure the Rust backend is running on http://localhost:8080
2. Enter a file path (e.g., `test_example.js`) in the input field
3. Click "Analyze" to visualize the code execution
4. Use the timeline controls to play/pause/scrub through the execution
5. Watch the animated data flow as values travel between function blocks

## Features

- **Interactive Timeline**: Play, pause, and scrub through execution
- **Animated Data Flow**: Visual representation of data traveling between blocks
- **Function Blocks**: Each function is represented as a block with its variables
- **Real-time Highlighting**: Active blocks and edges are highlighted during playback
- **Speed Control**: Adjust playback speed (0.5x, 1x, 2x, 5x)

