/**
 * Timeline component - Animation playback controls
 */

import React, { useState, useCallback, useRef, useEffect } from 'react';

export interface TimelineProps {
  /** Current frame index */
  currentFrame: number;
  /** Total number of frames */
  totalFrames: number;
  /** Frame times (if available) */
  frameTimes?: number[];
  /** Is playing */
  isPlaying: boolean;
  /** Play direction (1 = forward, -1 = backward) */
  playDirection?: 1 | -1;
  /** Playback speed multiplier */
  speed: number;
  /** Loop mode */
  loopMode: 'once' | 'loop' | 'pingpong';
  /** On play/pause */
  onPlayPause?: () => void;
  /** On stop (reset to first frame) */
  onStop?: () => void;
  /** On frame change */
  onFrameChange?: (frame: number) => void;
  /** On speed change */
  onSpeedChange?: (speed: number) => void;
  /** On loop mode change */
  onLoopModeChange?: (mode: 'once' | 'loop' | 'pingpong') => void;
  /** Go to first frame */
  onFirst?: () => void;
  /** Go to previous frame */
  onPrevious?: () => void;
  /** Go to next frame */
  onNext?: () => void;
  /** Go to last frame */
  onLast?: () => void;
  /** Theme */
  theme?: 'light' | 'dark';
}

/**
 * Format time in seconds to display string
 */
function formatTime(seconds: number): string {
  if (seconds < 0.001) return `${(seconds * 1e6).toFixed(1)} μs`;
  if (seconds < 1) return `${(seconds * 1e3).toFixed(2)} ms`;
  return `${seconds.toFixed(4)} s`;
}

/**
 * Timeline - Animation playback controls with scrubber
 */
export function Timeline({
  currentFrame,
  totalFrames,
  frameTimes,
  isPlaying,
  playDirection = 1,
  speed,
  loopMode,
  onPlayPause,
  onStop,
  onFrameChange,
  onSpeedChange,
  onLoopModeChange,
  onFirst,
  onPrevious,
  onNext,
  onLast,
  theme = 'dark',
}: TimelineProps) {
  const [isDragging, setIsDragging] = useState(false);
  const [showSpeedMenu, setShowSpeedMenu] = useState(false);
  const trackRef = useRef<HTMLDivElement>(null);

  const isDark = theme === 'dark';

  const styles = {
    container: {
      display: 'flex',
      flexDirection: 'column' as const,
      padding: '12px 16px',
      backgroundColor: isDark ? '#2d2d2d' : '#ffffff',
      borderTop: `1px solid ${isDark ? '#444' : '#ddd'}`,
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
    },
    scrubberRow: {
      display: 'flex',
      alignItems: 'center',
      gap: '12px',
      marginBottom: '8px',
    },
    frameInfo: {
      fontSize: '12px',
      color: isDark ? '#888' : '#666',
      minWidth: '80px',
      textAlign: 'right' as const,
    },
    timeInfo: {
      fontSize: '12px',
      color: isDark ? '#888' : '#666',
      minWidth: '80px',
    },
    track: {
      flex: 1,
      height: '8px',
      backgroundColor: isDark ? '#444' : '#ddd',
      borderRadius: '4px',
      cursor: 'pointer',
      position: 'relative' as const,
    },
    progress: {
      height: '100%',
      backgroundColor: '#4a9eff',
      borderRadius: '4px',
      transition: isDragging ? 'none' : 'width 0.05s',
    },
    thumb: {
      position: 'absolute' as const,
      top: '50%',
      transform: 'translate(-50%, -50%)',
      width: '16px',
      height: '16px',
      backgroundColor: '#4a9eff',
      borderRadius: '50%',
      boxShadow: '0 2px 4px rgba(0, 0, 0, 0.3)',
      cursor: 'grab',
    },
    controlsRow: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      gap: '4px',
    },
    button: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      width: '36px',
      height: '36px',
      backgroundColor: isDark ? '#444' : '#f0f0f0',
      border: 'none',
      borderRadius: '6px',
      color: isDark ? '#e0e0e0' : '#333',
      fontSize: '16px',
      cursor: 'pointer',
      transition: 'background-color 0.15s',
    } as React.CSSProperties,
    playButton: {
      width: '44px',
      height: '44px',
      backgroundColor: '#4a9eff',
      color: '#fff',
      fontSize: '20px',
    } as React.CSSProperties,
    speedButton: {
      position: 'relative' as const,
      minWidth: '50px',
      fontSize: '12px',
      fontWeight: 500,
    },
    speedMenu: {
      position: 'absolute' as const,
      bottom: '100%',
      left: '50%',
      transform: 'translateX(-50%)',
      backgroundColor: isDark ? '#383838' : '#fff',
      borderRadius: '8px',
      boxShadow: isDark
        ? '0 4px 12px rgba(0, 0, 0, 0.4)'
        : '0 4px 12px rgba(0, 0, 0, 0.15)',
      padding: '4px',
      marginBottom: '8px',
      zIndex: 10,
    },
    speedOption: {
      display: 'block',
      width: '100%',
      padding: '8px 16px',
      backgroundColor: 'transparent',
      border: 'none',
      borderRadius: '4px',
      color: isDark ? '#e0e0e0' : '#333',
      fontSize: '12px',
      cursor: 'pointer',
      textAlign: 'left' as const,
      whiteSpace: 'nowrap' as const,
    } as React.CSSProperties,
    loopButton: {
      fontSize: '14px',
    },
    rightControls: {
      marginLeft: 'auto',
      display: 'flex',
      gap: '4px',
      alignItems: 'center',
    },
  };

  const progress =
    totalFrames > 1 ? currentFrame / (totalFrames - 1) : 0;
  const currentTime = frameTimes?.[currentFrame] ?? 0;

  // Handle scrubber interaction
  const handleTrackClick = useCallback(
    (e: React.MouseEvent) => {
      const track = trackRef.current;
      if (!track || !onFrameChange) return;

      const rect = track.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const ratio = Math.max(0, Math.min(1, x / rect.width));
      const frame = Math.round(ratio * (totalFrames - 1));
      onFrameChange(frame);
    },
    [totalFrames, onFrameChange]
  );

  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      setIsDragging(true);
      handleTrackClick(e);
    },
    [handleTrackClick]
  );

  const handleMouseMove = useCallback(
    (e: MouseEvent) => {
      if (!isDragging) return;
      const track = trackRef.current;
      if (!track || !onFrameChange) return;

      const rect = track.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const ratio = Math.max(0, Math.min(1, x / rect.width));
      const frame = Math.round(ratio * (totalFrames - 1));
      onFrameChange(frame);
    },
    [isDragging, totalFrames, onFrameChange]
  );

  const handleMouseUp = useCallback(() => {
    setIsDragging(false);
  }, []);

  // Add global mouse listeners for dragging
  useEffect(() => {
    if (isDragging) {
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
      return () => {
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
      };
    }
  }, [isDragging, handleMouseMove, handleMouseUp]);

  // Keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement) return;

      switch (e.key) {
        case ' ':
          e.preventDefault();
          onPlayPause?.();
          break;
        case 'ArrowLeft':
          e.preventDefault();
          if (e.shiftKey) onFirst?.();
          else onPrevious?.();
          break;
        case 'ArrowRight':
          e.preventDefault();
          if (e.shiftKey) onLast?.();
          else onNext?.();
          break;
        case 'Home':
          e.preventDefault();
          onFirst?.();
          break;
        case 'End':
          e.preventDefault();
          onLast?.();
          break;
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [onPlayPause, onFirst, onPrevious, onNext, onLast]);

  const speedOptions = [0.1, 0.25, 0.5, 1, 2, 4, 8];

  const loopIcons: Record<string, string> = {
    once: '➡️',
    loop: '🔁',
    pingpong: '🔄',
  };

  const loopTitles: Record<string, string> = {
    once: 'Play once',
    loop: 'Loop',
    pingpong: 'Ping-pong',
  };

  const nextLoopMode = (): 'once' | 'loop' | 'pingpong' => {
    if (loopMode === 'once') return 'loop';
    if (loopMode === 'loop') return 'pingpong';
    return 'once';
  };

  return (
    <div style={styles.container}>
      {/* Scrubber */}
      <div style={styles.scrubberRow}>
        <div style={styles.frameInfo}>
          {currentFrame + 1} / {totalFrames}
        </div>
        <div
          ref={trackRef}
          style={styles.track}
          onClick={handleTrackClick}
          onMouseDown={handleMouseDown}
        >
          <div
            style={{
              ...styles.progress,
              width: `${progress * 100}%`,
            }}
          />
          <div
            style={{
              ...styles.thumb,
              left: `${progress * 100}%`,
              cursor: isDragging ? 'grabbing' : 'grab',
            }}
          />
        </div>
        <div style={styles.timeInfo}>{formatTime(currentTime)}</div>
      </div>

      {/* Controls */}
      <div style={styles.controlsRow}>
        {/* First Frame */}
        <button
          style={styles.button}
          onClick={onFirst}
          title="First frame (Home)"
        >
          ⏮
        </button>

        {/* Previous Frame */}
        <button
          style={styles.button}
          onClick={onPrevious}
          title="Previous frame (←)"
        >
          ⏪
        </button>

        {/* Play/Pause */}
        <button
          style={{ ...styles.button, ...styles.playButton }}
          onClick={onPlayPause}
          title={isPlaying ? 'Pause (Space)' : 'Play (Space)'}
        >
          {isPlaying ? '⏸' : '▶'}
        </button>

        {/* Next Frame */}
        <button
          style={styles.button}
          onClick={onNext}
          title="Next frame (→)"
        >
          ⏩
        </button>

        {/* Last Frame */}
        <button
          style={styles.button}
          onClick={onLast}
          title="Last frame (End)"
        >
          ⏭
        </button>

        {/* Stop */}
        <button
          style={styles.button}
          onClick={onStop}
          title="Stop"
        >
          ⏹
        </button>

        <div style={styles.rightControls}>
          {/* Speed */}
          <div style={{ position: 'relative' }}>
            <button
              style={{ ...styles.button, ...styles.speedButton }}
              onClick={() => setShowSpeedMenu(!showSpeedMenu)}
              title="Playback speed"
            >
              {speed}x
            </button>
            {showSpeedMenu && (
              <div style={styles.speedMenu}>
                {speedOptions.map((s) => (
                  <button
                    key={s}
                    style={{
                      ...styles.speedOption,
                      backgroundColor:
                        s === speed
                          ? isDark
                            ? '#4a9eff33'
                            : '#4a9eff22'
                          : 'transparent',
                    }}
                    onClick={() => {
                      onSpeedChange?.(s);
                      setShowSpeedMenu(false);
                    }}
                  >
                    {s}x
                  </button>
                ))}
              </div>
            )}
          </div>

          {/* Loop Mode */}
          <button
            style={{ ...styles.button, ...styles.loopButton }}
            onClick={() => onLoopModeChange?.(nextLoopMode())}
            title={loopTitles[loopMode]}
          >
            {loopIcons[loopMode]}
          </button>
        </div>
      </div>
    </div>
  );
}

export default Timeline;
