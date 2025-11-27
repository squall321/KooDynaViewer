/**
 * KooDynaViewer Desktop Application
 *
 * Full-featured d3plot viewer with native file system access via Tauri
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
import { useTauriViewer } from './hooks/useTauriViewer';
import { openFileDialog } from './tauri/commands';

export function App() {
  // Tauri viewer state
  const [viewerState, viewerActions] = useTauriViewer();

  // UI state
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

  // Part visibility state
  const [partVisibility, setPartVisibility] = useState<Map<number, boolean>>(new Map());
  const [selectedParts, setSelectedParts] = useState<number[]>([]);

  // Render mode
  const [renderMode, setRenderMode] = useState<'solid' | 'wireframe' | 'solid+wireframe'>('solid');

  // Convert backend parts to viewer parts
  const viewerParts: PartInfo[] = viewerState.parts.map((p) => ({
    id: p.id,
    name: p.name,
    elementCount: p.element_count,
    visible: partVisibility.get(p.id) ?? true,
  }));

  // Initialize part visibility when parts are loaded
  useEffect(() => {
    if (viewerState.parts.length > 0) {
      const visibility = new Map<number, boolean>();
      viewerState.parts.forEach((p) => visibility.set(p.id, true));
      setPartVisibility(visibility);
    }
  }, [viewerState.parts]);

  // Update contour range when data changes
  useEffect(() => {
    if (autoRange && contourVariable && viewerState.isLoaded) {
      const updateRange = async () => {
        let data: Float32Array | null = null;

        if (contourVariable === 'von_mises_stress') {
          data = await viewerActions.getVonMisesStress(viewerState.currentFrame);
        } else if (contourVariable === 'plastic_strain') {
          data = await viewerActions.getPlasticStrain(viewerState.currentFrame);
        } else if (contourVariable.startsWith('displacement')) {
          data = await viewerActions.getDisplacements(viewerState.currentFrame);
        }

        if (data && data.length > 0) {
          let min = Infinity;
          let max = -Infinity;
          for (let i = 0; i < data.length; i++) {
            if (data[i] < min) min = data[i];
            if (data[i] > max) max = data[i];
          }
          if (min !== Infinity && max !== -Infinity) {
            setContourRange({ min, max });
          }
        }
      };

      updateRange();
    }
  }, [autoRange, contourVariable, viewerState.currentFrame, viewerState.isLoaded, viewerActions]);

  // Handle file drop
  const handleDrop = useCallback(
    async (e: DragEvent<HTMLDivElement>) => {
      e.preventDefault();
      setIsDragOver(false);

      // Get file path from drop event
      const items = e.dataTransfer.items;
      if (items.length > 0) {
        const item = items[0];
        if (item.kind === 'file') {
          // In Tauri, we get the full path
          const file = item.getAsFile();
          if (file) {
            // Note: In Tauri, file.path contains the full system path
            const filePath = (file as File & { path?: string }).path;
            if (filePath) {
              await viewerActions.loadFile(filePath);
            }
          }
        }
      }
    },
    [viewerActions]
  );

  // Handle drag events
  const handleDragOver = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragOver(true);
  }, []);

  const handleDragLeave = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragOver(false);
  }, []);

  // Handle file open
  const handleOpenFile = useCallback(async () => {
    await viewerActions.openFile();
  }, [viewerActions]);

  // Reset viewer
  const handleReset = useCallback(() => {
    viewerActions.reset();
    setContourVariable(undefined);
    setPartVisibility(new Map());
    setSelectedParts([]);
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

  const handleViewChange = useCallback(
    (view: 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'isometric') => {
      viewportRef.current?.setView(view);
    },
    []
  );

  const handleScreenshot = useCallback(async () => {
    const blob = await viewportRef.current?.screenshot('png');
    if (blob) {
      // In desktop app, use native save dialog
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'koodyna-screenshot.png';
      a.click();
      URL.revokeObjectURL(url);
    }
  }, []);

  // Fullscreen toggle
  const [isFullscreen, setIsFullscreen] = useState(false);
  const handleFullscreen = useCallback(() => {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen();
      setIsFullscreen(true);
    } else {
      document.exitFullscreen();
      setIsFullscreen(false);
    }
  }, []);

  // Get available contour variables
  const availableVariables: ContourVariable[] = [];
  if (viewerState.frameCount > 0) {
    availableVariables.push('displacement_x', 'displacement_y', 'displacement_z', 'displacement_mag');
    availableVariables.push('von_mises_stress');
    availableVariables.push('plastic_strain');
  }

  // Extract filename from path
  const fileName = viewerState.filePath?.split(/[/\\]/).pop() || '';

  return (
    <div className="h-screen flex flex-col bg-gray-900 text-white">
      {/* Header */}
      <header className="p-3 bg-gray-800 border-b border-gray-700 flex items-center gap-4">
        <h1 className="text-lg font-bold text-blue-400">KooDynaViewer</h1>

        {/* File info */}
        {viewerState.isLoaded && (
          <div className="flex items-center gap-2 text-sm text-gray-400">
            <span className="text-gray-500">|</span>
            <span title={viewerState.filePath || ''}>{fileName}</span>
          </div>
        )}

        <div className="flex-1" />

        {/* Open file button */}
        <button
          onClick={handleOpenFile}
          className="px-4 py-1.5 bg-blue-600 hover:bg-blue-700 rounded text-sm font-medium transition-colors flex items-center gap-2"
        >
          <span>📂</span>
          Open File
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
        {viewerState.isLoaded && (
          <button
            onClick={handleReset}
            className="px-4 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm font-medium transition-colors"
          >
            Reset
          </button>
        )}
      </header>

      {/* Main content */}
      <main
        className={`flex-1 flex overflow-hidden ${isDragOver ? 'bg-blue-900/20' : ''}`}
        onDrop={handleDrop}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
      >
        {/* Left sidebar - Part Tree */}
        {showPartTree && viewerState.isLoaded && (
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

        {/* Main viewport area */}
        <div className="flex-1 relative">
          {/* Loading state */}
          {viewerState.isLoading && (
            <div className="absolute inset-0 flex items-center justify-center bg-gray-900/80 z-10">
              <div className="text-center">
                <div className="w-12 h-12 border-4 border-blue-500 border-t-transparent rounded-full animate-spin mx-auto mb-4" />
                <div className="mb-2">Loading d3plot...</div>
                {viewerState.progress > 0 && (
                  <div className="w-48 h-2 bg-gray-700 rounded mx-auto">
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
              <div className="text-center max-w-md p-6 bg-gray-800 rounded-lg">
                <div className="text-red-400 font-bold mb-2 text-lg">Error loading file</div>
                <div className="text-sm text-gray-400 mb-4">{viewerState.error.message}</div>
                <button
                  onClick={handleReset}
                  className="px-4 py-2 bg-gray-700 hover:bg-gray-600 rounded text-sm"
                >
                  Dismiss
                </button>
              </div>
            </div>
          )}

          {/* Viewport */}
          {viewerState.isLoaded ? (
            <>
              <Viewport
                ref={viewportRef}
                nodes={viewerState.deformedNodes || viewerState.nodes || undefined}
                elements={viewerState.elements || undefined}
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
                  onFullscreen={handleFullscreen}
                  isFullscreen={isFullscreen}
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
                <div className="absolute top-4 left-4 bg-gray-800/90 backdrop-blur rounded-lg p-3 text-xs z-10 space-y-1">
                  <div className="font-medium text-gray-300 mb-2">{viewerState.meshInfo.title || 'Model Info'}</div>
                  <div className="flex justify-between gap-4">
                    <span className="text-gray-500">Nodes:</span>
                    <span>{viewerState.meshInfo.node_count.toLocaleString()}</span>
                  </div>
                  <div className="flex justify-between gap-4">
                    <span className="text-gray-500">Elements:</span>
                    <span>{viewerState.meshInfo.element_count.toLocaleString()}</span>
                  </div>
                  <div className="flex justify-between gap-4">
                    <span className="text-gray-500">Parts:</span>
                    <span>{viewerState.meshInfo.part_count}</span>
                  </div>
                  <div className="flex justify-between gap-4">
                    <span className="text-gray-500">States:</span>
                    <span>{viewerState.frameCount}</span>
                  </div>
                </div>
              )}
            </>
          ) : (
            // Drop zone / Welcome screen
            !viewerState.isLoading &&
            !viewerState.error && (
              <div className="flex items-center justify-center h-full">
                <div className="text-center">
                  <div
                    className={`w-80 h-56 border-2 border-dashed rounded-xl flex flex-col items-center justify-center mb-6 transition-colors ${
                      isDragOver ? 'border-blue-500 bg-blue-500/10' : 'border-gray-600 hover:border-gray-500'
                    }`}
                  >
                    <svg
                      className="w-16 h-16 text-gray-500 mb-4"
                      fill="none"
                      stroke="currentColor"
                      viewBox="0 0 24 24"
                    >
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth={1.5}
                        d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
                      />
                    </svg>
                    <p className="text-gray-400 text-lg mb-2">Drop d3plot file here</p>
                    <p className="text-gray-600 text-sm">or</p>
                  </div>
                  <button
                    onClick={handleOpenFile}
                    className="px-6 py-3 bg-blue-600 hover:bg-blue-700 rounded-lg text-base font-medium transition-colors"
                  >
                    Browse Files
                  </button>
                  <p className="text-gray-600 text-sm mt-4">Supports LS-DYNA d3plot binary files</p>
                </div>
              </div>
            )
          )}
        </div>

        {/* Right sidebar - Contour Panel */}
        {showContourPanel && viewerState.isLoaded && (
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
      {viewerState.isLoaded && viewerState.frameCount > 1 && (
        <Timeline
          currentFrame={viewerState.currentFrame}
          totalFrames={viewerState.frameCount}
          isPlaying={viewerState.isPlaying}
          speed={viewerState.fps / 30}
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

      {/* Status bar */}
      <footer className="px-4 py-1.5 bg-gray-800 border-t border-gray-700 flex items-center justify-between text-xs text-gray-500">
        <div className="flex items-center gap-4">
          <span>KooDynaViewer Desktop</span>
          {viewerState.isLoaded && viewerState.boundingBox && (
            <span>
              Bounds: [{viewerState.boundingBox.min.map((v) => v.toFixed(1)).join(', ')}] - [
              {viewerState.boundingBox.max.map((v) => v.toFixed(1)).join(', ')}]
            </span>
          )}
        </div>
        <div className="flex items-center gap-4">
          {viewerState.isLoaded && <span>Frame {viewerState.currentFrame + 1} / {viewerState.frameCount}</span>}
          <span className="text-green-500">● Ready</span>
        </div>
      </footer>
    </div>
  );
}

export default App;
