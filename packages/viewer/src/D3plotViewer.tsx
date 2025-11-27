/**
 * Main D3plot viewer component
 */

import React, { useEffect, useRef, useState } from 'react';
import type { D3plotViewerProps, MeshInfo } from './types';
import { useD3plot } from './hooks/useD3plot';

/**
 * D3plotViewer - Main component for visualizing LS-DYNA d3plot results
 *
 * @example
 * ```tsx
 * // From URL
 * <D3plotViewer source="https://example.com/model.d3plot" />
 *
 * // From File (drag & drop)
 * <D3plotViewer source={file} />
 *
 * // With options
 * <D3plotViewer
 *   source={file}
 *   contourVariable="von_mises_stress"
 *   colorMap="jet"
 *   onLoad={(info) => console.log('Loaded:', info)}
 * />
 * ```
 */
export function D3plotViewer({
  source,
  width = '100%',
  height = '100%',
  theme = 'dark',
  contourVariable,
  colorMap = 'jet',
  contourRange = 'auto',
  sectionPlanes = [],
  initialFrame = 0,
  autoPlay = false,
  fps = 30,
  showToolbar = true,
  showTimeline = true,
  showPartTree = true,
  showContourPanel = true,
  showColorLegend = true,
  onLoad,
  onError,
  onFrameChange,
  onPartSelect,
  onNodeSelect,
}: D3plotViewerProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);
  const [meshInfo, setMeshInfo] = useState<MeshInfo | null>(null);

  const { data, load, progress } = useD3plot();

  // Load data when source changes
  useEffect(() => {
    const loadData = async () => {
      setLoading(true);
      setError(null);

      try {
        await load(source);

        // TODO: Extract mesh info from loaded data
        const info: MeshInfo = {
          nodeCount: 0,
          elementCount: 0,
          partCount: 0,
          stateCount: 0,
          boundingBox: {
            min: [0, 0, 0],
            max: [0, 0, 0],
          },
          availableVariables: [],
        };

        setMeshInfo(info);
        onLoad?.(info);
      } catch (err) {
        const error = err instanceof Error ? err : new Error(String(err));
        setError(error);
        onError?.(error);
      } finally {
        setLoading(false);
      }
    };

    loadData();
  }, [source, load, onLoad, onError]);

  // Container style
  const containerStyle: React.CSSProperties = {
    width: typeof width === 'number' ? `${width}px` : width,
    height: typeof height === 'number' ? `${height}px` : height,
    position: 'relative',
    overflow: 'hidden',
    backgroundColor: theme === 'dark' ? '#1a1a1a' : '#f5f5f5',
  };

  // Render loading state
  if (loading) {
    return (
      <div style={containerStyle} ref={containerRef}>
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            height: '100%',
            color: theme === 'dark' ? '#fff' : '#333',
          }}
        >
          <div style={{ marginBottom: '1rem' }}>Loading d3plot...</div>
          {progress > 0 && (
            <div
              style={{
                width: '200px',
                height: '4px',
                backgroundColor: theme === 'dark' ? '#333' : '#ddd',
                borderRadius: '2px',
              }}
            >
              <div
                style={{
                  width: `${progress * 100}%`,
                  height: '100%',
                  backgroundColor: '#4a9eff',
                  borderRadius: '2px',
                  transition: 'width 0.2s',
                }}
              />
            </div>
          )}
        </div>
      </div>
    );
  }

  // Render error state
  if (error) {
    return (
      <div style={containerStyle} ref={containerRef}>
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            height: '100%',
            color: '#ff4444',
            padding: '2rem',
            textAlign: 'center',
          }}
        >
          <div style={{ marginBottom: '0.5rem', fontWeight: 'bold' }}>
            Error loading d3plot
          </div>
          <div style={{ fontSize: '0.875rem', opacity: 0.8 }}>
            {error.message}
          </div>
        </div>
      </div>
    );
  }

  // Render viewer
  return (
    <div
      style={containerStyle}
      ref={containerRef}
      className={`koodyna-viewer koodyna-viewer--${theme}`}
    >
      {/* Main canvas for WebGPU rendering */}
      <canvas
        ref={canvasRef}
        style={{
          width: '100%',
          height: '100%',
          display: 'block',
        }}
      />

      {/* TODO: Add toolbar */}
      {showToolbar && (
        <div style={{ position: 'absolute', top: 0, left: 0, right: 0 }}>
          {/* Toolbar placeholder */}
        </div>
      )}

      {/* TODO: Add timeline */}
      {showTimeline && (
        <div style={{ position: 'absolute', bottom: 0, left: 0, right: 0 }}>
          {/* Timeline placeholder */}
        </div>
      )}

      {/* TODO: Add part tree */}
      {showPartTree && (
        <div style={{ position: 'absolute', top: 0, left: 0, bottom: 0 }}>
          {/* Part tree placeholder */}
        </div>
      )}

      {/* TODO: Add contour panel */}
      {showContourPanel && (
        <div style={{ position: 'absolute', top: 0, right: 0 }}>
          {/* Contour panel placeholder */}
        </div>
      )}

      {/* TODO: Add color legend */}
      {showColorLegend && (
        <div style={{ position: 'absolute', bottom: '60px', right: '10px' }}>
          {/* Color legend placeholder */}
        </div>
      )}
    </div>
  );
}
