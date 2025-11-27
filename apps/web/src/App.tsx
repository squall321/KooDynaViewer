/**
 * KooDynaViewer Web Demo Application
 *
 * Full-featured d3plot viewer with WASM backend
 */

import React, { useState, useCallback, useRef, useEffect, DragEvent } from 'react';
import {
  Viewport,
  ContourPanel,
  PartTree,
  Timeline,
  Toolbar,
  ColorLegend,
  type ViewportRef,
  type ContourVariable,
  type ColorMapType,
  type PartInfo,
} from '@koodyna/viewer';
import { useWasmViewer } from './hooks/useWasmViewer';
import { WebGPUHelpDialog } from './components/WebGPUHelpDialog';

/**
 * Filter and sort d3plot files from a file list.
 * Identifies base d3plot file and continuation files (d3plot01, d3plot02, etc.)
 * and returns them in the correct order.
 */
function filterAndSortD3plotFiles(files: File[]): File[] {
  // Find d3plot files
  const d3plotFiles: { file: File; order: number }[] = [];

  for (const file of files) {
    const name = file.name.toLowerCase();

    // Match d3plot, d3plot01, d3plot02, etc.
    if (name === 'd3plot') {
      d3plotFiles.push({ file, order: -1 }); // Base file first
    } else {
      const match = name.match(/^d3plot(\d+)$/);
      if (match) {
        d3plotFiles.push({ file, order: parseInt(match[1], 10) });
      }
    }
  }

  // Sort: base file first, then numbered files in order
  d3plotFiles.sort((a, b) => a.order - b.order);

  return d3plotFiles.map(f => f.file);
}

// Note: Early WebGPU initialization removed - it was causing device loss issues
// WebGPU is now initialized only in the Viewport component after WASM is loaded

// Global log capture for debugging
const capturedLogs: string[] = [];
const originalConsoleLog = console.log;
const originalConsoleError = console.error;
const originalConsoleWarn = console.warn;

console.log = (...args) => {
  capturedLogs.push(`[LOG] ${args.map(a => typeof a === 'object' ? JSON.stringify(a) : a).join(' ')}`);
  originalConsoleLog.apply(console, args);
};
console.error = (...args) => {
  capturedLogs.push(`[ERROR] ${args.map(a => typeof a === 'object' ? JSON.stringify(a) : a).join(' ')}`);
  originalConsoleError.apply(console, args);
};
console.warn = (...args) => {
  capturedLogs.push(`[WARN] ${args.map(a => typeof a === 'object' ? JSON.stringify(a) : a).join(' ')}`);
  originalConsoleWarn.apply(console, args);
};

// Export logs to window for easy access
(window as any).getLogs = () => capturedLogs.join('\n');
(window as any).downloadLogs = () => {
  const blob = new Blob([capturedLogs.join('\n')], { type: 'text/plain' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'koodyna-debug.log';
  a.click();
  URL.revokeObjectURL(url);
};

export function App() {
  // WASM viewer state
  const [viewerState, viewerActions] = useWasmViewer();

  // UI state
  const [urlInput, setUrlInput] = useState('');
  const [isDragOver, setIsDragOver] = useState(false);
  const [showPartTree, setShowPartTree] = useState(true);
  const [showContourPanel, setShowContourPanel] = useState(true);

  // Viewport ref
  const viewportRef = useRef<ViewportRef>(null);

  // Contour state
  const [contourVariable, setContourVariable] = useState<ContourVariable | undefined>(undefined);
  const [colorMap, setColorMap] = useState<ColorMapType>('jet');
  const [contourRange, setContourRange] = useState({ min: 0, max: 1 });
  const [autoRange, setAutoRange] = useState(true);
  const [contourLevels, setContourLevels] = useState(0);
  const [contourScalars, setContourScalars] = useState<Float32Array | null>(null);

  // Part visibility state
  const [partVisibility, setPartVisibility] = useState<Map<number, boolean>>(new Map());
  const [selectedParts, setSelectedParts] = useState<number[]>([]);

  // Render mode
  const [renderMode, setRenderMode] = useState<'solid' | 'wireframe' | 'solid+wireframe'>('solid');

  // WebGPU help dialog state
  const [showWebGPUHelp, setShowWebGPUHelp] = useState(false);
  const [webgpuErrorType, setWebgpuErrorType] = useState<'not-supported' | 'device-lost' | 'software-rendering' | 'general'>('general');

  // Debug log state
  const [debugLogs, setDebugLogs] = useState<string[]>([]);
  const addLog = (msg: string) => {
    setDebugLogs(prev => [...prev.slice(-19), `[${new Date().toLocaleTimeString()}] ${msg}`]);
  };

  // Convert WASM parts to viewer parts (filter out undefined due to WASM externref issues)
  const viewerParts: PartInfo[] = viewerState.parts
    .filter((p): p is NonNullable<typeof p> => p != null && p.id !== undefined)
    .map((p) => ({
      id: p.id,
      name: p.name,
      elementCount: p.element_count,
      visible: partVisibility.get(p.id) ?? true,
    }));

  // Initialize part visibility when parts are loaded
  useEffect(() => {
    if (viewerState.parts.length > 0) {
      const visibility = new Map<number, boolean>();
      viewerState.parts.forEach((p) => {
        if (p != null && p.id !== undefined) {
          visibility.set(p.id, true);
        }
      });
      setPartVisibility(visibility);
    }
  }, [viewerState.parts]);

  // Debug logging for state changes
  useEffect(() => {
    addLog(`WASM initialized: ${viewerState.isInitialized}`);
  }, [viewerState.isInitialized]);

  useEffect(() => {
    if (viewerState.isLoading) {
      addLog('Loading file...');
    }
  }, [viewerState.isLoading]);

  useEffect(() => {
    if (viewerState.error) {
      addLog(`ERROR: ${viewerState.error.message}`);
    }
  }, [viewerState.error]);

  useEffect(() => {
    if (viewerState.meshInfo) {
      addLog(`Mesh loaded: ${viewerState.meshInfo.node_count} nodes, ${viewerState.meshInfo.element_count} elements`);
    }
  }, [viewerState.meshInfo]);

  // Track if we need to call fitAll after WebGPU is ready
  const [needsFitAll, setNeedsFitAll] = useState(false);
  const [webgpuReady, setWebgpuReady] = useState(false);

  // Mark that we need fitAll when data loads
  useEffect(() => {
    if (viewerState.nodes && viewerState.elements) {
      addLog(`Data ready: ${viewerState.nodes.length / 3} nodes, ${viewerState.elements.length / 3} triangles`);
      setNeedsFitAll(true);
    }
  }, [viewerState.nodes, viewerState.elements]);

  // Call fitAll when both data is ready AND WebGPU is ready
  useEffect(() => {
    if (needsFitAll && webgpuReady && viewportRef.current) {
      viewportRef.current.fitAll();
      addLog('Camera fitAll called (WebGPU ready)');
      setNeedsFitAll(false);
    }
  }, [needsFitAll, webgpuReady]);

  const handleViewportReady = useCallback(() => {
    addLog('WebGPU ready callback received');
    setWebgpuReady(true);
  }, []);

  // Handle WebGPU errors from Viewport
  const handleWebGPUError = useCallback((error: string) => {
    addLog(`WebGPU error: ${error}`);
    if (error.includes('not supported') || error.includes('WebGPU')) {
      setWebgpuErrorType('not-supported');
    } else if (error.includes('device lost') || error.includes('Device lost')) {
      setWebgpuErrorType('device-lost');
    } else {
      setWebgpuErrorType('general');
    }
    setShowWebGPUHelp(true);
  }, []);

  // Update contour range and scalars when data changes
  useEffect(() => {
    if (contourVariable && viewerState.currentFrame !== undefined) {
      let data: Float32Array | null = null;

      // Use node-based data functions for proper contour rendering
      // All these return one value per node for smooth interpolation
      if (contourVariable === 'von_mises_stress') {
        // Node-averaged Von Mises stress from shell elements
        data = viewerActions.getVonMisesStress(viewerState.currentFrame);
      } else if (contourVariable === 'plastic_strain') {
        // Node-averaged plastic strain from shell/solid elements
        data = viewerActions.getPlasticStrain(viewerState.currentFrame);
      } else if (contourVariable === 'displacement_mag') {
        // Displacement magnitude (already node-based)
        data = viewerActions.getDisplacementMagnitude(viewerState.currentFrame);
      } else if (contourVariable === 'displacement_x') {
        // X-component of displacement
        const disp = viewerActions.getDisplacements(viewerState.currentFrame);
        if (disp && disp.length >= 3) {
          const nodeCount = disp.length / 3;
          const result = new Float32Array(nodeCount);
          for (let i = 0; i < nodeCount; i++) {
            result[i] = disp[i * 3];
          }
          data = result;
        }
      } else if (contourVariable === 'displacement_y') {
        // Y-component of displacement
        const disp = viewerActions.getDisplacements(viewerState.currentFrame);
        if (disp && disp.length >= 3) {
          const nodeCount = disp.length / 3;
          const result = new Float32Array(nodeCount);
          for (let i = 0; i < nodeCount; i++) {
            result[i] = disp[i * 3 + 1];
          }
          data = result;
        }
      } else if (contourVariable === 'displacement_z') {
        // Z-component of displacement
        const disp = viewerActions.getDisplacements(viewerState.currentFrame);
        if (disp && disp.length >= 3) {
          const nodeCount = disp.length / 3;
          const result = new Float32Array(nodeCount);
          for (let i = 0; i < nodeCount; i++) {
            result[i] = disp[i * 3 + 2];
          }
          data = result;
        }
      }

      // Update scalars for viewport
      setContourScalars(data);

      if (data && data.length > 0 && autoRange) {
        let min = Infinity;
        let max = -Infinity;
        let validCount = 0;
        let zeroCount = 0;

        for (let i = 0; i < data.length; i++) {
          const v = data[i];
          // Skip NaN and Inf values
          if (!Number.isFinite(v)) continue;
          if (v === 0) {
            zeroCount++;
            continue; // Skip zeros for stress-type variables (they're usually unconnected nodes)
          }
          validCount++;
          if (v < min) min = v;
          if (v > max) max = v;
        }

        console.log(`[App] Contour range: ${contourVariable}, total=${data.length}, valid=${validCount}, zeros=${zeroCount}, range=[${min.toExponential(2)}, ${max.toExponential(2)}]`);

        // If all values were zero, use 0-1 range
        if (validCount === 0) {
          min = 0;
          max = 1;
        }

        if (min !== Infinity && max !== -Infinity) {
          setContourRange({ min, max });
        }
      }
    } else {
      setContourScalars(null);
    }
  }, [autoRange, contourVariable, viewerState.currentFrame, viewerActions]);

  // Handle file drop - supports multiple files (d3plot family)
  const handleDrop = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragOver(false);

    const files = Array.from(e.dataTransfer.files);
    if (files.length > 0) {
      // Filter and sort d3plot files
      const d3plotFiles = filterAndSortD3plotFiles(files);
      if (d3plotFiles.length > 0) {
        viewerActions.loadFiles(d3plotFiles);
      } else {
        // Single file fallback
        viewerActions.loadFile(files[0]);
      }
    }
  }, [viewerActions]);

  // Handle drag events
  const handleDragOver = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragOver(true);
  }, []);

  const handleDragLeave = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragOver(false);
  }, []);

  // Handle URL submit
  const handleUrlSubmit = useCallback(
    (e: React.FormEvent) => {
      e.preventDefault();
      if (urlInput.trim()) {
        viewerActions.loadUrl(urlInput.trim());
      }
    },
    [urlInput, viewerActions]
  );

  // Handle file input - supports multiple files and folder selection
  const handleFileInput = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const files = Array.from(e.target.files || []);
      if (files.length > 0) {
        // Filter and sort d3plot files
        const d3plotFiles = filterAndSortD3plotFiles(files);
        if (d3plotFiles.length > 0) {
          viewerActions.loadFiles(d3plotFiles);
        } else {
          // Single file fallback
          viewerActions.loadFile(files[0]);
        }
      }
    },
    [viewerActions]
  );

  // Handle folder input for d3plot family
  const handleFolderInput = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const files = Array.from(e.target.files || []);
      if (files.length > 0) {
        const d3plotFiles = filterAndSortD3plotFiles(files);
        if (d3plotFiles.length > 0) {
          viewerActions.loadFiles(d3plotFiles);
        }
      }
    },
    [viewerActions]
  );

  // Reset viewer
  const handleReset = useCallback(() => {
    setUrlInput('');
    viewerActions.reset();
    setContourVariable(undefined);
    setPartVisibility(new Map());
    setSelectedParts([]);
  }, [viewerActions]);

  // Load test data from server
  const handleLoadTestData = useCallback(async () => {
    try {
      // Load test d3plot files from public/test-data/ (results folder)
      // d3plot (base) + d3plot01 ~ d3plot51 (52 files total, ~3.5GB)
      const fileNames = ['d3plot'];
      for (let i = 1; i <= 51; i++) {
        fileNames.push(`d3plot${i.toString().padStart(2, '0')}`);
      }
      const files: File[] = [];

      console.log('Loading test data from server...');

      for (const name of fileNames) {
        const url = `/test-data/${name}`;
        console.log(`  Fetching: ${url}`);

        const response = await fetch(url);
        if (!response.ok) {
          console.warn(`  Failed to fetch ${name}: ${response.status}`);
          continue;
        }

        const blob = await response.blob();
        const file = new File([blob], name, { type: 'application/octet-stream' });
        files.push(file);
        console.log(`  Loaded: ${name} (${(file.size / 1024 / 1024).toFixed(1)} MB)`);
      }

      if (files.length > 0) {
        console.log(`Loading ${files.length} test files into viewer...`);
        viewerActions.loadFiles(files);
      } else {
        console.error('No test files found');
      }
    } catch (error) {
      console.error('Failed to load test data:', error);
    }
  }, [viewerActions]);

  // Part tree handlers
  const handlePartVisibilityChange = useCallback((partId: number, visible: boolean) => {
    setPartVisibility((prev) => {
      const next = new Map(prev);
      next.set(partId, visible);
      return next;
    });
  }, []);

  const handleShowAllParts = useCallback(() => {
    setPartVisibility((prev) => {
      const next = new Map(prev);
      prev.forEach((_, key) => next.set(key, true));
      return next;
    });
  }, []);

  const handleHideAllParts = useCallback(() => {
    setPartVisibility((prev) => {
      const next = new Map(prev);
      prev.forEach((_, key) => next.set(key, false));
      return next;
    });
  }, []);

  const handleInvertVisibility = useCallback(() => {
    setPartVisibility((prev) => {
      const next = new Map(prev);
      prev.forEach((visible, key) => next.set(key, !visible));
      return next;
    });
  }, []);

  // Viewport handlers
  const handleFitAll = useCallback(() => {
    viewportRef.current?.fitAll();
  }, []);

  const handleViewChange = useCallback((view: 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'isometric') => {
    viewportRef.current?.setView(view);
  }, []);

  const handleScreenshot = useCallback(async () => {
    const blob = await viewportRef.current?.screenshot('png');
    if (blob) {
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'koodyna-screenshot.png';
      a.click();
      URL.revokeObjectURL(url);
    }
  }, []);

  // Get available contour variables
  const availableVariables: ContourVariable[] = [];
  if (viewerState.frameCount > 0) {
    availableVariables.push('displacement_x', 'displacement_y', 'displacement_z', 'displacement_mag');
    availableVariables.push('von_mises_stress');
    availableVariables.push('plastic_strain');
  }

  // Check if data is loaded
  const hasData = viewerState.nodes !== null && viewerState.elements !== null;

  return (
    <div className="h-screen flex flex-col bg-gray-900 text-white">
      {/* Header */}
      <header className="p-4 bg-gray-800 border-b border-gray-700 flex items-center gap-4">
        <h1 className="text-xl font-bold">KooDynaViewer</h1>

        {/* URL input */}
        <form onSubmit={handleUrlSubmit} className="flex-1 max-w-xl flex gap-2">
          <input
            type="text"
            value={urlInput}
            onChange={(e) => setUrlInput(e.target.value)}
            placeholder="Enter d3plot URL..."
            className="flex-1 px-3 py-1.5 bg-gray-700 border border-gray-600 rounded text-sm focus:outline-none focus:border-blue-500"
          />
          <button
            type="submit"
            className="px-4 py-1.5 bg-blue-600 hover:bg-blue-700 rounded text-sm font-medium transition-colors"
          >
            Load
          </button>
        </form>

        {/* File input */}
        <label className="px-4 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm font-medium cursor-pointer transition-colors">
          Open File
          <input
            type="file"
            accept="*"
            multiple
            onChange={handleFileInput}
            className="hidden"
          />
        </label>

        {/* Folder input for d3plot family */}
        <label className="px-4 py-1.5 bg-blue-700 hover:bg-blue-600 rounded text-sm font-medium cursor-pointer transition-colors">
          Open Folder
          <input
            type="file"
            // @ts-expect-error webkitdirectory is non-standard but widely supported
            webkitdirectory=""
            onChange={handleFolderInput}
            className="hidden"
          />
        </label>

        {/* Load test data button */}
        <button
          onClick={handleLoadTestData}
          className="px-4 py-1.5 bg-green-600 hover:bg-green-700 rounded text-sm font-medium transition-colors"
        >
          Load Test Data
        </button>

        {/* Toggle buttons */}
        <button
          onClick={() => setShowPartTree(!showPartTree)}
          className={`px-3 py-1.5 rounded text-sm font-medium transition-colors ${
            showPartTree ? 'bg-blue-600' : 'bg-gray-700 hover:bg-gray-600'
          }`}
        >
          Parts
        </button>
        <button
          onClick={() => setShowContourPanel(!showContourPanel)}
          className={`px-3 py-1.5 rounded text-sm font-medium transition-colors ${
            showContourPanel ? 'bg-blue-600' : 'bg-gray-700 hover:bg-gray-600'
          }`}
        >
          Contour
        </button>

        {/* Reset button */}
        {hasData && (
          <button
            onClick={handleReset}
            className="px-4 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm font-medium transition-colors"
          >
            Reset
          </button>
        )}

        {/* WebGPU Help button */}
        <button
          onClick={() => setShowWebGPUHelp(true)}
          className="px-3 py-1.5 bg-orange-600 hover:bg-orange-500 rounded text-sm font-medium transition-colors"
          title="WebGPU Troubleshooting"
        >
          ?
        </button>
      </header>

      {/* Main content */}
      <main
        className={`flex-1 flex min-h-0 overflow-hidden ${isDragOver ? 'bg-blue-900/20' : ''}`}
        onDrop={handleDrop}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
      >
        {/* Left sidebar - Part Tree */}
        {showPartTree && hasData && (
          <div className="w-72 border-r border-gray-700 overflow-hidden">
            <PartTree
              parts={viewerParts}
              selectedParts={selectedParts}
              onSelectionChange={setSelectedParts}
              onVisibilityChange={handlePartVisibilityChange}
              onShowAll={handleShowAllParts}
              onHideAll={handleHideAllParts}
              onInvertVisibility={handleInvertVisibility}
              theme="dark"
              width="100%"
              height="100%"
            />
          </div>
        )}

        {/* Main viewport area - must have explicit size for WebGPU canvas */}
        <div className="flex-1 relative overflow-hidden" style={{ minWidth: '1px', minHeight: '1px' }}>
          {/* Loading state */}
          {viewerState.isLoading && (
            <div className="absolute inset-0 flex items-center justify-center bg-gray-900/80 z-10">
              <div className="text-center">
                <div className="mb-4">Loading d3plot...</div>
                {viewerState.progress > 0 && (
                  <div className="w-48 h-2 bg-gray-700 rounded">
                    <div
                      className="h-full bg-blue-500 rounded transition-all"
                      style={{ width: `${viewerState.progress * 100}%` }}
                    />
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Error state */}
          {viewerState.error && (
            <div className="absolute inset-0 flex items-center justify-center bg-gray-900/80 z-10">
              <div className="text-center text-red-400">
                <div className="font-bold mb-2">Error loading file</div>
                <div className="text-sm">{viewerState.error.message}</div>
              </div>
            </div>
          )}

          {/* Viewport */}
          {hasData ? (
            <div style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, width: '100%', height: '100%' }}>
              <Viewport
                ref={viewportRef}
                nodes={viewerState.deformedNodes || viewerState.nodes || undefined}
                elements={viewerState.elements || undefined}
                scalars={contourScalars || undefined}
                contourRange={contourVariable ? [contourRange.min, contourRange.max] : undefined}
                colorMap={colorMap}
                onLog={addLog}
                onReady={handleViewportReady}
                onError={handleWebGPUError}
                partVisibility={partVisibility}
                wireframe={renderMode === 'wireframe'}
                showEdges={renderMode === 'solid+wireframe'}
                backgroundColor={[0.1, 0.1, 0.1, 1.0]}
              />

              {/* Toolbar */}
              <div className="absolute top-4 left-1/2 transform -translate-x-1/2 z-10">
                <Toolbar
                  renderMode={renderMode}
                  onRenderModeChange={setRenderMode}
                  onViewChange={handleViewChange}
                  onFitAll={handleFitAll}
                  onScreenshot={handleScreenshot}
                  theme="dark"
                />
              </div>

              {/* Color Legend */}
              {contourVariable && (
                <div className="absolute bottom-24 right-4 z-10">
                  <ColorLegend
                    variable={contourVariable}
                    min={contourRange.min}
                    max={contourRange.max}
                    colorMap={colorMap}
                    theme="dark"
                    discreteLevels={contourLevels}
                  />
                </div>
              )}

              {/* Mesh Info */}
              {viewerState.meshInfo && (
                <div className="absolute top-4 left-4 bg-gray-800/80 backdrop-blur rounded p-3 text-xs z-10">
                  <div>Nodes: {viewerState.meshInfo.node_count.toLocaleString()}</div>
                  <div>Elements: {viewerState.meshInfo.element_count.toLocaleString()}</div>
                  <div>Parts: {viewerState.meshInfo.part_count}</div>
                  <div>States: {viewerState.frameCount}</div>
                </div>
              )}
            </div>
          ) : (
            // Drop zone
            !viewerState.isLoading && !viewerState.error && (
              <div className="absolute inset-0 flex items-center justify-center">
                <div className="text-center">
                  <div
                    className={`w-64 h-48 border-2 border-dashed rounded-lg flex items-center justify-center mb-4 transition-colors ${
                      isDragOver
                        ? 'border-blue-500 bg-blue-500/10'
                        : 'border-gray-600'
                    }`}
                  >
                    <div className="text-gray-400">
                      <svg
                        className="w-12 h-12 mx-auto mb-2"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                      >
                        <path
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          strokeWidth={2}
                          d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
                        />
                      </svg>
                      <p>Drop d3plot file here</p>
                    </div>
                  </div>
                  <p className="text-gray-500 text-sm">
                    or enter a URL above to load from remote
                  </p>
                  {!viewerState.isInitialized && (
                    <p className="text-yellow-500 text-sm mt-4">
                      Initializing WASM module...
                    </p>
                  )}
                </div>
              </div>
            )
          )}
        </div>

        {/* Right sidebar - Contour Panel */}
        {showContourPanel && hasData && (
          <div className="w-72 border-l border-gray-700 p-4 overflow-y-auto">
            <ContourPanel
              availableVariables={availableVariables}
              selectedVariable={contourVariable}
              onVariableChange={setContourVariable}
              colorMap={colorMap}
              onColorMapChange={setColorMap}
              range={contourRange}
              autoRange={autoRange}
              onRangeChange={setContourRange}
              onAutoRangeChange={setAutoRange}
              levels={contourLevels}
              onLevelsChange={setContourLevels}
              theme="dark"
            />
          </div>
        )}
      </main>

      {/* Timeline */}
      {hasData && viewerState.frameCount > 1 && (
        <Timeline
          currentFrame={viewerState.currentFrame}
          totalFrames={viewerState.frameCount}
          isPlaying={viewerState.isPlaying}
          speed={1}
          loopMode="loop"
          onPlayPause={() => (viewerState.isPlaying ? viewerActions.pause() : viewerActions.play())}
          onStop={viewerActions.stop}
          onFrameChange={viewerActions.setFrame}
          onFirst={() => viewerActions.setFrame(0)}
          onPrevious={viewerActions.prevFrame}
          onNext={viewerActions.nextFrame}
          onLast={() => viewerActions.setFrame(viewerState.frameCount - 1)}
          onSpeedChange={(s) => viewerActions.setFps(30 * s)}
          theme="dark"
        />
      )}

      {/* Debug Log Panel */}
      <div className="h-32 bg-gray-950 border-t border-gray-700 flex flex-col">
        <div className="flex items-center justify-between px-2 py-1 bg-gray-800 border-b border-gray-700">
          <span className="text-xs font-medium text-gray-400">
            Debug Log | {viewerState.isInitialized ? 'WASM Ready' : 'Loading WASM...'}
          </span>
          <div className="flex gap-2">
            <button
              onClick={() => {
                const logs = (window as any).getLogs?.() || '';
                fetch('/api/logs', { method: 'POST', body: logs })
                  .then(() => alert('Logs sent to server! Check debug-logs.txt'))
                  .catch(err => alert('Failed to send logs: ' + err));
              }}
              className="text-xs text-yellow-400 hover:text-yellow-300 font-bold"
            >
              Send to Server
            </button>
            <button
              onClick={() => {
                const logs = (window as any).getLogs?.() || '';
                navigator.clipboard.writeText(logs).then(() => alert('Logs copied to clipboard!'));
              }}
              className="text-xs text-green-400 hover:text-green-300"
            >
              Copy All Logs
            </button>
            <button
              onClick={() => (window as any).downloadLogs?.()}
              className="text-xs text-blue-400 hover:text-blue-300"
            >
              Download Logs
            </button>
            <button
              onClick={() => setDebugLogs([])}
              className="text-xs text-gray-500 hover:text-gray-300"
            >
              Clear
            </button>
          </div>
        </div>
        <div className="flex-1 overflow-y-auto p-2 font-mono text-xs">
          {debugLogs.length === 0 ? (
            <div className="text-gray-600">No logs yet...</div>
          ) : (
            debugLogs.map((log, i) => (
              <div
                key={i}
                className={`${log.includes('ERROR') ? 'text-red-400' : 'text-gray-400'}`}
              >
                {log}
              </div>
            ))
          )}
        </div>
      </div>

      {/* WebGPU Help Dialog */}
      <WebGPUHelpDialog
        isOpen={showWebGPUHelp}
        onClose={() => setShowWebGPUHelp(false)}
        errorType={webgpuErrorType}
      />
    </div>
  );
}
