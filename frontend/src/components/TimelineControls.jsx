import React from 'react';
import './TimelineControls.css';

function TimelineControls({
  currentTime,
  totalDuration,
  isPlaying,
  playbackSpeed,
  onPlay,
  onPause,
  onSeek,
  onReset,
  onSpeedChange,
  eventCount
}) {
  const percentage = totalDuration > 0 ? (currentTime / totalDuration) * 100 : 0;
  const currentSeconds = totalDuration > 0 ? (currentTime / 1000).toFixed(1) : '0.0';
  const totalSeconds = totalDuration > 0 ? (totalDuration / 1000).toFixed(1) : '0.0';
  
  return (
    <div className="timeline-controls">
      <div className="controls-row">
        <button 
          onClick={isPlaying ? onPause : onPlay}
          className="play-pause-btn"
          title={isPlaying ? 'Pause' : 'Play'}
        >
          {isPlaying ? '⏸️' : '▶️'}
        </button>
        
        <button 
          onClick={onReset}
          className="reset-btn"
          title="Reset to beginning"
        >
          ⏮️
        </button>
        
        <div className="timeline-slider-container">
          <input
            type="range"
            min="0"
            max={totalDuration || 1}
            value={currentTime}
            onChange={(e) => onSeek(Number(e.target.value))}
            className="timeline-slider"
            step="0.1"
          />
          <div className="timeline-progress" style={{ width: `${percentage}%` }} />
        </div>
        
        <div className="time-display">
          {currentSeconds}s / {totalSeconds}s
        </div>
        
        <div className="speed-control">
          <label>Speed:</label>
          <select 
            value={playbackSpeed} 
            onChange={(e) => onSpeedChange(Number(e.target.value))}
            className="speed-select"
          >
            <option value="0.5">0.5x</option>
            <option value="1">1x</option>
            <option value="2">2x</option>
            <option value="5">5x</option>
          </select>
        </div>
      </div>
      
      <div className="controls-info">
        <span className="info-item">Events: {eventCount}</span>
        <span className="info-item">Duration: {totalSeconds}s</span>
      </div>
    </div>
  );
}

export default TimelineControls;

