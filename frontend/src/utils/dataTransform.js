/**
 * Transform timeline events into React Flow nodes and edges
 * Uses only timeline data (ignoring timestamps) to create connections based on data flow sequence
 */
export function transformASTToFlow(enrichedAst, timeline) {
  const nodes = [];
  const edges = [];
  const nodeMap = new Map(); // Maps function/variable names to node IDs
  const processedEdges = new Set();
  const edgeSequence = []; // Ordered sequence of edges for animation
  
  if (!timeline || !timeline.events || timeline.events.length === 0) {
    return { nodes, edges, totalDuration: 0 };
  }
  
  // Step 1: Collect all unique functions and variables from timeline events
  const functions = new Set();
  const variables = new Set();
  const variableValues = new Map(); // variable_name -> latest value
  
  timeline.events.forEach(event => {
    if (event.function_name) {
      functions.add(event.function_name);
    }
    if (event.variable_name) {
      variables.add(event.variable_name);
      // Store the latest value for each variable
      if (event.variable_value !== undefined) {
        variableValues.set(event.variable_name, event.variable_value);
      }
    }
  });
  
  // Step 2: Create nodes for each function
  Array.from(functions).forEach((funcName, index) => {
    const blockId = `func-${funcName}`;
    nodes.push({
      id: blockId,
      type: 'customBlock',
      position: { x: index * 400, y: 150 },
      data: {
        label: funcName,
        type: 'function',
        variables: []
      }
    });
    nodeMap.set(funcName, blockId);
  });
  
  // Step 3: Create nodes for each variable
  Array.from(variables).forEach((varName, index) => {
    const varBlockId = `var-${varName}`;
    const varValue = variableValues.get(varName);
    nodes.push({
      id: varBlockId,
      type: 'customBlock',
      position: { 
        x: (functions.size + index) * 400, 
        y: 150 
      },
      data: {
        label: varName,
        type: 'variable',
        variables: [{ name: varName, value: varValue }],
        currentValue: varValue // Store current value for marker display
      }
    });
    nodeMap.set(varName, varBlockId);
  });
  
  // Step 4: Create edges based on timeline event sequence (ignoring timestamps)
  // Process events in order to track data flow: variableWrite → functionCall → functionReturn → variableWrite
  timeline.events.forEach((event, index) => {
    // Case 1: Variable write → Function call (data goes into function)
    if (event.event_type === 'variableWrite' && event.variable_name && event.variable_value !== undefined) {
      const varBlockId = nodeMap.get(event.variable_name);
      if (!varBlockId) return;
      
      // Look forward to find where this variable value is used
      for (let i = index + 1; i < timeline.events.length; i++) {
        const nextEvent = timeline.events[i];
        
        // Check if next event is a function call that uses this variable
        if (nextEvent.event_type === 'functionCall' && nextEvent.function_name) {
          const funcBlockId = nodeMap.get(nextEvent.function_name);
          if (!funcBlockId) continue;
          
          // Check if the variable value is in the function arguments
          const isUsed = nextEvent.arguments && 
            Array.isArray(nextEvent.arguments) &&
            nextEvent.arguments.some(arg => {
              const argValue = Array.isArray(arg) ? arg[0] : arg;
              return argValue === event.variable_value ||
                JSON.stringify(argValue) === JSON.stringify(event.variable_value);
            });
          
          if (isUsed) {
            const edgeId = `${varBlockId}-${funcBlockId}-${index}`;
            if (!processedEdges.has(edgeId)) {
              edges.push({
                id: edgeId,
                source: varBlockId,
                target: funcBlockId,
                type: 'smoothstep',
                animated: false,
                style: { stroke: '#007bff', strokeWidth: 3 },
                label: `${event.variable_name}: ${JSON.stringify(event.variable_value)}`,
                labelStyle: { fill: '#007bff', fontWeight: 600 },
                data: {
                  variableName: event.variable_name,
                  variableValue: event.variable_value,
                  sequence: edgeSequence.length,
                  eventType: 'variableToFunction'
                }
              });
              edgeSequence.push(edgeId);
              processedEdges.add(edgeId);
            }
            break; // Found the connection, move to next event
          }
        }
      }
    }
    
    // Case 2: Function return → Variable write (function output goes to variable)
    else if (event.event_type === 'functionReturn' && event.function_name && event.return_value !== undefined) {
      const funcBlockId = nodeMap.get(event.function_name);
      if (!funcBlockId) return;
      
      // Look forward to find where this return value goes
      for (let i = index + 1; i < timeline.events.length; i++) {
        const nextEvent = timeline.events[i];
        
        // Check if return value is assigned to a variable
        if (nextEvent.event_type === 'variableWrite' && nextEvent.variable_name) {
          const varBlockId = nodeMap.get(nextEvent.variable_name);
          if (!varBlockId) continue;
          
          // Check if return value matches variable value
          const matches = nextEvent.variable_value === event.return_value ||
            JSON.stringify(nextEvent.variable_value) === JSON.stringify(event.return_value);
          
          if (matches) {
            const edgeId = `${funcBlockId}-${varBlockId}-${index}`;
            if (!processedEdges.has(edgeId)) {
              edges.push({
                id: edgeId,
                source: funcBlockId,
                target: varBlockId,
                type: 'smoothstep',
                animated: false,
                style: { stroke: '#28a745', strokeWidth: 3 },
                label: `${nextEvent.variable_name}: ${JSON.stringify(event.return_value)}`,
                labelStyle: { fill: '#28a745', fontWeight: 600 },
                data: {
                  variableName: nextEvent.variable_name,
                  variableValue: event.return_value,
                  sequence: edgeSequence.length,
                  eventType: 'functionToVariable'
                }
              });
              edgeSequence.push(edgeId);
              processedEdges.add(edgeId);
            }
            break;
          }
        }
        // Check if return value goes directly to another function
        else if (nextEvent.event_type === 'functionCall' && nextEvent.function_name) {
          const nextFuncBlockId = nodeMap.get(nextEvent.function_name);
          if (!nextFuncBlockId) continue;
          
          // Check if return value is in the function arguments
          const isUsed = nextEvent.arguments &&
            Array.isArray(nextEvent.arguments) &&
            nextEvent.arguments.some(arg => {
              const argValue = Array.isArray(arg) ? arg[0] : arg;
              return argValue === event.return_value ||
                JSON.stringify(argValue) === JSON.stringify(event.return_value);
            });
          
          if (isUsed) {
            const edgeId = `${funcBlockId}-${nextFuncBlockId}-${index}`;
            if (!processedEdges.has(edgeId)) {
              edges.push({
                id: edgeId,
                source: funcBlockId,
                target: nextFuncBlockId,
                type: 'smoothstep',
                animated: false,
                style: { stroke: '#ff6b6b', strokeWidth: 3 },
                label: `return: ${JSON.stringify(event.return_value)}`,
                labelStyle: { fill: '#ff6b6b', fontWeight: 600 },
                data: {
                  variableName: 'return',
                  variableValue: event.return_value,
                  sequence: edgeSequence.length,
                  eventType: 'functionToFunction'
                }
              });
              edgeSequence.push(edgeId);
              processedEdges.add(edgeId);
            }
            break;
          }
        }
      }
    }
    
    // Case 3: Function call - look backwards to find source variable
    else if (event.event_type === 'functionCall' && event.function_name) {
      const funcBlockId = nodeMap.get(event.function_name);
      if (!funcBlockId) return;
      
      // Look backwards to find the source variable
      for (let i = index - 1; i >= 0; i--) {
        const prevEvent = timeline.events[i];
        
        if (prevEvent.event_type === 'variableWrite' && prevEvent.variable_name) {
          const varBlockId = nodeMap.get(prevEvent.variable_name);
          if (!varBlockId) continue;
          
          // Check if this variable value is in the function arguments
          const isUsed = event.arguments &&
            Array.isArray(event.arguments) &&
            event.arguments.some(arg => {
              const argValue = Array.isArray(arg) ? arg[0] : arg;
              return argValue === prevEvent.variable_value ||
                JSON.stringify(argValue) === JSON.stringify(prevEvent.variable_value);
            });
          
          if (isUsed) {
            const edgeId = `${varBlockId}-${funcBlockId}-${index}`;
            if (!processedEdges.has(edgeId)) {
              edges.push({
                id: edgeId,
                source: varBlockId,
                target: funcBlockId,
                type: 'smoothstep',
                animated: false,
                style: { stroke: '#007bff', strokeWidth: 3 },
                label: `${prevEvent.variable_name}: ${JSON.stringify(prevEvent.variable_value)}`,
                labelStyle: { fill: '#007bff', fontWeight: 600 },
                data: {
                  variableName: prevEvent.variable_name,
                  variableValue: prevEvent.variable_value,
                  sequence: edgeSequence.length,
                  eventType: 'variableToFunction'
                }
              });
              edgeSequence.push(edgeId);
              processedEdges.add(edgeId);
            }
            break;
          }
        }
        // Also check if previous event was a function return
        else if (prevEvent.event_type === 'functionReturn' && prevEvent.function_name) {
          const prevFuncBlockId = nodeMap.get(prevEvent.function_name);
          if (!prevFuncBlockId) continue;
          
          // Check if return value is used in this function call
          const isUsed = event.arguments &&
            Array.isArray(event.arguments) &&
            prevEvent.return_value !== undefined &&
            event.arguments.some(arg => {
              const argValue = Array.isArray(arg) ? arg[0] : arg;
              return argValue === prevEvent.return_value ||
                JSON.stringify(argValue) === JSON.stringify(prevEvent.return_value);
            });
          
          if (isUsed) {
            const edgeId = `${prevFuncBlockId}-${funcBlockId}-${index}`;
            if (!processedEdges.has(edgeId)) {
              edges.push({
                id: edgeId,
                source: prevFuncBlockId,
                target: funcBlockId,
                type: 'smoothstep',
                animated: false,
                style: { stroke: '#ff6b6b', strokeWidth: 3 },
                label: `return: ${JSON.stringify(prevEvent.return_value)}`,
                labelStyle: { fill: '#ff6b6b', fontWeight: 600 },
                data: {
                  variableName: 'return',
                  variableValue: prevEvent.return_value,
                  sequence: edgeSequence.length,
                  eventType: 'functionToFunction'
                }
              });
              edgeSequence.push(edgeId);
              processedEdges.add(edgeId);
            }
            break;
          }
        }
      }
    }
  });
  
  // Sort edges by sequence for proper animation order
  edges.sort((a, b) => (a.data?.sequence || 0) - (b.data?.sequence || 0));
  
  // Calculate total duration based on number of edges (not timeline timestamps)
  const totalDuration = edges.length * 4000; // 4 seconds per edge
  
  return { nodes, edges, totalDuration };
}

export function getFlow() {
  const nodes = [
    {
      id: 'var-input',
      type: 'customBlock',
      position: { x: 0, y: 150 },
      data: {
        label: 'input',
        type: 'variable',
        variables: [{ name: 'input', value: 5 }],
        currentValue: 5
      }
    },
    {
      id: 'func-doubleValue',
      type: 'customBlock',
      position: { x: 400, y: 150 },
      data: {
        label: 'doubleValue',
        type: 'function',
        variables: []
      }
    },
    {
      id: 'var-doubled',
      type: 'customBlock',
      position: { x: 800, y: 150 },
      data: {
        label: 'doubled',
        type: 'variable',
        variables: [{ name: 'doubled', value: 10 }],
        currentValue: 10
      }
    }
  ];

  const edges = [
    {
      id: 'edge-input-to-doubleValue',
      source: 'var-input',
      target: 'func-doubleValue',
      type: 'smoothstep',
      animated: false,
      style: { stroke: '#007bff', strokeWidth: 3 },
      label: 'input: 5',
      labelStyle: { fill: '#007bff', fontWeight: 600 },
      data: {
        variableName: 'input',
        variableValue: 5,
        sequence: 0,
        eventType: 'variableToFunction'
      }
    },
    {
      id: 'edge-doubleValue-to-doubled',
      source: 'func-doubleValue',
      target: 'var-doubled',
      type: 'smoothstep',
      animated: false,
      style: { stroke: '#28a745', strokeWidth: 3 },
      label: 'doubled: 10',
      labelStyle: { fill: '#28a745', fontWeight: 600 },
      data: {
        variableName: 'doubled',
        variableValue: 10,
        sequence: 1,
        eventType: 'functionToVariable'
      }
    }
  ];

  const totalDuration = edges.length * 4000; // 4 seconds per edge

  return { nodes, edges, totalDuration };
}
