import React, { useEffect, useState } from 'react';
import { useReactFlow } from 'reactflow';
import './ValueMarker.css';

/**
 * Animated marker that moves along an edge showing variable name and value
 */
function ValueMarker({ edge, progress, variableName, variableValue }) {
  const { getNode, getViewport, screenToFlowCoordinate } = useReactFlow();
  const [position, setPosition] = useState({ x: 0, y: 0 });
  
  useEffect(() => {
    if (!edge || progress < 0 || progress > 1) return;
    
    const updatePosition = () => {
      try {
        const sourceNode = getNode(edge.source);
        const targetNode = getNode(edge.target);
        
        if (!sourceNode || !targetNode) return;
        
        // Get node positions (center bottom for source, center top for target)
        const sourceX = sourceNode.position.x + (sourceNode.width || 200) / 2;
        const sourceY = sourceNode.position.y + (sourceNode.height || 100);
        const targetX = targetNode.position.x + (targetNode.width || 200) / 2;
        const targetY = targetNode.position.y;
        
        // Interpolate along the edge
        const t = progress;
        const flowX = sourceX + (targetX - sourceX) * t;
        const flowY = sourceY + (targetY - sourceY) * t;
        
        // Convert flow coordinates to screen coordinates
        const viewport = getViewport();
        const screenX = (flowX * viewport.zoom) + viewport.x;
        const screenY = (flowY * viewport.zoom) + viewport.y;
        
        setPosition({ x: screenX, y: screenY });
      } catch (e) {
        console.warn('Could not calculate marker position:', e);
      }
    };
    
    updatePosition();
    
    // Update on viewport changes
    const interval = setInterval(updatePosition, 100);
    return () => clearInterval(interval);
  }, [edge, progress, getNode, getViewport]);
  
  if (progress < 0 || progress > 1 || !variableName) return null;
  
  const displayValue = variableValue !== undefined 
    ? JSON.stringify(variableValue) 
    : 'undefined';
  
  return (
    <div
      className="value-marker"
      style={{
        position: 'absolute',
        left: `${position.x}px`,
        top: `${position.y}px`,
        transform: 'translate(-50%, -50%)',
      }}
    >
      <div className="marker-content">
        <span className="marker-name">{variableName}:</span>
        <span className="marker-value">{displayValue}</span>
      </div>
    </div>
  );
}

export default ValueMarker;

