import React, { useState } from 'react';
import axios from 'axios';
import FlowVisualization from './components/FlowVisualization';
import './App.css';

const API_BASE_URL = 'http://localhost:8080';

function App() {
  const [timeline, setTimeline] = useState(null);
  const [enrichedAst, setEnrichedAst] = useState(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState(null);
  const [filePath, setFilePath] = useState('test_example.js');

  const analyzeFile = async () => {
    if (!filePath.trim()) {
      setError('Please enter a file path');
      return;
    }

    setLoading(true);
    setError(null);
    
    try {
      const response = await axios.post(`${API_BASE_URL}/api/analyze`, {
        file_path: filePath
      });
      
      setTimeline(response.data.timeline);
      setEnrichedAst(response.data.enriched_ast);
      console.log('Timeline:', response.data.timeline);
      console.log('Enriched AST:', response.data.enriched_ast);
    } catch (err) {
      console.error('Analysis failed:', err);
      setError(err.response?.data || err.message || 'Analysis failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="app">
      <div className="header">
        <h1>Code Dataflow Visualizer</h1>
        <div className="controls">
          <input
            type="text"
            value={filePath}
            onChange={(e) => setFilePath(e.target.value)}
            placeholder="Enter file path (e.g., test_example.js)"
            className="file-input"
          />
          <button onClick={analyzeFile} disabled={loading} className="analyze-btn">
            {loading ? 'Analyzing...' : 'Analyze'}
          </button>
        </div>
        {error && <div className="error">{error}</div>}
      </div>
      
      {loading && (
        <div className="loading">
          <div>Analyzing code and capturing runtime data...</div>
        </div>
      )}
      
      {timeline && enrichedAst && !loading && (
        <FlowVisualization timeline={timeline} enrichedAst={enrichedAst} />
      )}
      
      {!timeline && !loading && (
        <div className="welcome">
          <p>Enter a file path and click "Analyze" to visualize code execution</p>
        </div>
      )}
    </div>
  );
}

export default App;

