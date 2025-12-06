import React from 'react';
import { Handle, Position } from 'reactflow';
import './BlockNode.css';

function BlockNode({ data }) {
  const isActive = data.isActive || false;
  
  return (
    <div className={`block-node ${isActive ? 'active' : ''}`}>
      <Handle type="target" position={Position.Top} style={{ background: '#555' }} />
      
      <div className="block-header">
        <div className="block-type">{data.type === 'function' ? '⚙️' : '📝'}</div>
        <div className="block-name">{data.label}</div>
      </div>
      
      {data.variables && data.variables.length > 0 && (
        <div className="block-variables">
          <div className="variables-title">Variables:</div>
          {data.variables.map((v, i) => (
            <div key={i} className="variable-item">
              <span className="variable-name">{v.name}:</span>
              <span className="variable-value">
                {v.value !== undefined ? JSON.stringify(v.value) : 'undefined'}
              </span>
            </div>
          ))}
        </div>
      )}
      
      {data.events && data.events.length > 0 && (
        <div className="block-events">
          <div className="events-count">{data.events.length} events</div>
        </div>
      )}
      
      <Handle type="source" position={Position.Bottom} style={{ background: '#555' }} />
    </div>
  );
}

export default BlockNode;

