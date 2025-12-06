import React, { useState, useEffect, useMemo, useCallback } from 'react';
import ReactFlow, {
  Background,
  Controls,
  MiniMap,
  useNodesState,
  useEdgesState,
  ReactFlowProvider,
} from 'reactflow';
import 'reactflow/dist/style.css';
import BlockNode from './BlockNode';
import TimelineControls from './TimelineControls';
import ValueMarker from './ValueMarker';
import { transformASTToFlow, getFlow } from '../utils/dataTransform';
import './FlowVisualization.css';

const nodeTypes = {
  customBlock: BlockNode,
};

// Animation duration for each edge (in milliseconds) - slow and smooth
const EDGE_ANIMATION_DURATION = 4000; // 4 seconds per edge for smooth, slow animation

function FlowVisualization({ timeline, enrichedAst }) {
  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);
  const [currentTime, setCurrentTime] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [playbackSpeed, setPlaybackSpeed] = useState(1);
  
  const { nodes: flowNodes, edges: flowEdges, totalDuration } = useMemo(() => {
    return getFlow();
    
  }, [enrichedAst, timeline]);
  
  useEffect(() => {
    setNodes(flowNodes);
    setEdges(flowEdges);
    setCurrentTime(0);
    setIsPlaying(false);
  }, [flowNodes, flowEdges, setNodes, setEdges]);
  
  // Calculate total animation duration based on number of edges
  const animationDuration = useMemo(() => {
    return flowEdges.length * EDGE_ANIMATION_DURATION;
  }, [flowEdges.length]);
  
  // Animation logic - smooth, slow flow through edges
  useEffect(() => {
    if (!isPlaying || flowEdges.length === 0) return;
    
    // Store the starting progress when play begins
    const startProgress = currentTime;
    const startTimestamp = Date.now();
    
    const interval = setInterval(() => {
      const elapsed = (Date.now() - startTimestamp) * playbackSpeed;
      const elapsedProgress = elapsed / animationDuration;
      const newProgress = Math.min(1, startProgress + elapsedProgress);
      
      if (newProgress >= 1) {
        setCurrentTime(1);
        setIsPlaying(false);
      } else {
        setCurrentTime(newProgress);
      }
    }, 16); // ~60fps for smooth animation
    
    return () => clearInterval(interval);
  }, [isPlaying, playbackSpeed, animationDuration]); // Remove currentTime from deps to avoid restarting
  
  // Calculate which edge is active and its progress
  const { activeEdge, valueMarker } = useMemo(() => {
    if (flowEdges.length === 0) return { activeEdge: null, valueMarker: null };
    
    // Calculate which edge should be active based on current time (0-1)
    // Each edge gets equal time: edge 0 = 0 to 1/n, edge 1 = 1/n to 2/n, etc.
    const edgeTime = currentTime * flowEdges.length;
    const edgeIndex = Math.min(Math.floor(edgeTime), flowEdges.length - 1);
    const currentEdge = flowEdges[edgeIndex];
    console.log('currentEdge', currentEdge);
    
    // Calculate progress within the current edge (0 to 1)
    // If we're on edge 2 out of 3, and currentTime is 0.7:
    // edgeTime = 0.7 * 3 = 2.1
    // edgeIndex = 2
    // edgeProgress = 2.1 - 2 = 0.1 (10% through edge 2)
    const edgeProgress = Math.max(0, Math.min(1, edgeTime - edgeIndex));
    
    if (currentEdge && currentEdge.data) {
      // Get the target node to check its value
      const targetNode = flowNodes.find(n => n.id === currentEdge.target);
      const targetNodeValue = targetNode?.data?.currentValue;
      // If marker is at or near the end of the edge (progress >= 0.7), show target node's value
      // Otherwise show the value being transferred along the edge
      const isAtDestination = edgeProgress >= 0.7;

      
      let varName = currentEdge.data.variableName || 'value';
      let varValue = currentEdge.data.variableValue;
      console.log('varValue', varValue);
      
      // If at destination and target node has a value, use that
      if (isAtDestination && targetNodeValue !== undefined && targetNodeValue !== null) {
        // Get variable name from target node
        if (targetNode?.data?.type === 'variable' && targetNode?.data?.label) {
          varName = targetNode.data.label;
        } else if (targetNode?.data?.type === 'function' && currentEdge.data.eventType === 'functionToVariable') {
          // If going from function to variable, use the variable name from edge data
          varName = currentEdge.data.variableName || targetNode.data.label;
        }
        varValue = targetNodeValue;
        
        // Debug logging
        if (edgeProgress > 0.9) {
          console.log(`Marker at destination: ${varName} = ${varValue}`, {
            targetNode: targetNode?.data?.label,
            targetNodeValue,
            edgeProgress,
            edgeData: currentEdge.data
          });
        }
      }
      
      return {
        activeEdge: currentEdge,
        valueMarker: {
          edge: currentEdge,
          progress: edgeProgress,
          variableName: varName,
          variableValue: varValue
        }
      };
    }
    
    return { activeEdge: null, valueMarker: null };
  }, [currentTime, flowEdges, flowNodes]);
  
  // Update edges to show animation
  useEffect(() => {
    const updatedEdges = flowEdges.map(edge => {
      const isActive = activeEdge && edge.id === activeEdge.id;
      
      return {
        ...edge,
        animated: isActive,
        style: {
          ...edge.style,
          stroke: isActive ? '#ff6b6b' : edge.style?.stroke || '#007bff',
          strokeWidth: isActive ? 3 : 2,
          opacity: isActive ? 1 : 0.5
        }
      };
    });
    
    setEdges(updatedEdges);
    
    // Highlight active nodes
    const activeNodeIds = new Set();
    if (activeEdge) {
      activeNodeIds.add(activeEdge.source);
      activeNodeIds.add(activeEdge.target);
    }
    
    const updatedNodes = flowNodes.map(node => ({
      ...node,
      data: {
        ...node.data,
        isActive: activeNodeIds.has(node.id)
      }
    }));
    
    setNodes(updatedNodes);
  }, [activeEdge, flowEdges, flowNodes, setEdges, setNodes]);
  
  const handlePlay = useCallback(() => {
    setIsPlaying(true);
  }, []);
  
  const handlePause = useCallback(() => {
    setIsPlaying(false);
  }, []);
  
  const handleSeek = useCallback((timeMs) => {
    // Convert milliseconds to 0-1 progress
    const progress = animationDuration > 0 ? Math.max(0, Math.min(1, timeMs / animationDuration)) : 0;
    setCurrentTime(progress);
    setIsPlaying(false);
  }, [animationDuration]);
  
  const handleReset = useCallback(() => {
    setCurrentTime(0);
    setIsPlaying(false);
  }, []);
  
  const handleSpeedChange = useCallback((speed) => {
    setPlaybackSpeed(speed);
  }, []);
  
  // Convert progress (0-1) to time in milliseconds for display
  const currentTimeMs = currentTime * animationDuration;
  const totalTimeMs = animationDuration;
  
  return (
    <ReactFlowProvider>
      <div className="flow-container">
        <TimelineControls
          currentTime={currentTimeMs}
          totalDuration={totalTimeMs}
          isPlaying={isPlaying}
          playbackSpeed={playbackSpeed}
          onPlay={handlePlay}
          onPause={handlePause}
          onSeek={handleSeek}
          onReset={handleReset}
          onSpeedChange={handleSpeedChange}
          eventCount={flowEdges.length}
        />
        <div style={{ position: 'relative', width: '100%', height: '100%' }}>
          <ReactFlow
            nodes={nodes}
            edges={edges}
            onNodesChange={onNodesChange}
            onEdgesChange={onEdgesChange}
            nodeTypes={nodeTypes}
            fitView
            attributionPosition="bottom-left"
          >
            <Background />
            <Controls />
            <MiniMap />
          </ReactFlow>
          
          {/* Render animated value marker */}
          {valueMarker && (
            <div className="markers-overlay">
              <ValueMarker
                key={valueMarker.edge.id}
                edge={valueMarker.edge}
                progress={valueMarker.progress}
                variableName={valueMarker.variableName}
                variableValue={valueMarker.variableValue}
              />
            </div>
          )}
        </div>
      </div>
    </ReactFlowProvider>
  );
}

export default FlowVisualization;
