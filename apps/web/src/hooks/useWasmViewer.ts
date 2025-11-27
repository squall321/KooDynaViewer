/**
 * React hook for WASM-based D3plot viewing
 */

import { useState, useEffect, useCallback, useRef } from 'react';
import {
  initWasm,
  createReaderFromFile,
  createReaderFromFiles,
  createReaderFromUrl,
  createReaderFromBuffer,
  WasmD3plotReader,
  WasmMeshInfo,
  WasmBoundingBox,
  WasmPartInfo,
  WasmAnimationController,
  getWasm,
} from '../wasm';

export interface ViewerState {
  // Loading state
  isInitialized: boolean;
  isLoading: boolean;
  error: Error | null;
  progress: number;

  // Mesh data
  meshInfo: WasmMeshInfo | null;
  boundingBox: WasmBoundingBox | null;
  parts: WasmPartInfo[];

  // Geometry arrays (for WebGPU rendering)
  nodes: Float32Array | null;
  elements: Uint32Array | null;

  // Animation state
  currentFrame: number;
  frameCount: number;
  isPlaying: boolean;
  fps: number;

  // Current result data
  scalars: Float32Array | null;
  deformedNodes: Float32Array | null;
}

export interface ViewerActions {
  // Loading
  loadFile: (file: File) => Promise<void>;
  loadFiles: (files: File[]) => Promise<void>;
  loadUrl: (url: string) => Promise<void>;
  loadBuffer: (buffer: ArrayBuffer) => Promise<void>;
  reset: () => void;

  // Animation
  play: () => void;
  pause: () => void;
  stop: () => void;
  nextFrame: () => void;
  prevFrame: () => void;
  setFrame: (frame: number) => void;
  setFps: (fps: number) => void;

  // Data access
  getDisplacements: (frame: number) => Float32Array | null;
  getShellData: (frame: number) => Float32Array | null;
  getSolidData: (frame: number) => Float32Array | null;
  getDeformedNodes: (frame: number) => Float32Array | null;
  getDisplacementMagnitude: (frame: number) => Float32Array | null;
  getVonMisesStress: (frame: number) => Float32Array | null;
  getPlasticStrain: (frame: number) => Float32Array | null;
}

export type UseWasmViewerResult = [ViewerState, ViewerActions];

/**
 * Hook for managing WASM-based D3plot viewer state
 */
export function useWasmViewer(): UseWasmViewerResult {
  // State
  const [isInitialized, setIsInitialized] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);
  const [progress, setProgress] = useState(0);

  const [meshInfo, setMeshInfo] = useState<WasmMeshInfo | null>(null);
  const [boundingBox, setBoundingBox] = useState<WasmBoundingBox | null>(null);
  const [parts, setParts] = useState<WasmPartInfo[]>([]);
  const [nodes, setNodes] = useState<Float32Array | null>(null);
  const [elements, setElements] = useState<Uint32Array | null>(null);

  const [currentFrame, setCurrentFrame] = useState(0);
  const [frameCount, setFrameCount] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [fps, setFpsState] = useState(30);

  const [scalars, setScalars] = useState<Float32Array | null>(null);
  const [deformedNodes, setDeformedNodes] = useState<Float32Array | null>(null);

  // Refs for WASM objects (to avoid re-renders)
  const readerRef = useRef<WasmD3plotReader | null>(null);
  const animControllerRef = useRef<WasmAnimationController | null>(null);
  const animationFrameRef = useRef<number | null>(null);
  const lastFrameTimeRef = useRef<number>(0);

  // Initialize WASM on mount
  useEffect(() => {
    initWasm()
      .then(() => setIsInitialized(true))
      .catch((err) => setError(err));

    return () => {
      // Cleanup
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
      readerRef.current?.free();
      animControllerRef.current?.free();
    };
  }, []);

  // Animation loop
  useEffect(() => {
    if (!isPlaying || !animControllerRef.current) return;

    const animate = (timestamp: number) => {
      const controller = animControllerRef.current;
      if (!controller || !isPlaying) return;

      const elapsed = timestamp - lastFrameTimeRef.current;
      const frameDuration = 1000 / fps;

      if (elapsed >= frameDuration) {
        controller.next_frame();
        setCurrentFrame(controller.current_frame);

        // Update deformed nodes for current frame
        if (readerRef.current) {
          const frame = controller.current_frame;
          const newNodes = readerRef.current.get_deformed_nodes(frame);

          // Check if WASM returned empty array (indicates invalid/missing state data)
          if (newNodes.length === 0) {
            console.error(`[useWasmViewer] Frame ${frame}: Empty array returned - stopping at last valid frame`);
            // Stop animation and revert to previous frame
            controller.prev_frame();
            setCurrentFrame(controller.current_frame);
            setIsPlaying(false);
            return; // Exit animation loop
          }

          // Make a defensive copy to avoid any WASM memory invalidation issues
          const nodesCopy = new Float32Array(newNodes);

          // Debug: check for data anomalies - EVERY frame around boundary (10-25)
          if (frame < 30 || frame % 50 === 0) {
            const len = nodesCopy.length;
            let minVal = Infinity, maxVal = -Infinity;
            let nanCount = 0, infCount = 0;
            for (let i = 0; i < len; i++) {
              const v = nodesCopy[i];
              if (isNaN(v)) nanCount++;
              else if (!isFinite(v)) infCount++;
              else {
                if (v < minVal) minVal = v;
                if (v > maxVal) maxVal = v;
              }
            }
            console.log(`[useWasmViewer] Frame ${frame}: len=${len}, range=[${minVal.toFixed(2)}, ${maxVal.toFixed(2)}], NaN=${nanCount}, Inf=${infCount}`);
            if (len >= 3) {
              console.log(`[useWasmViewer] Frame ${frame} node0: (${nodesCopy[0].toFixed(4)}, ${nodesCopy[1].toFixed(4)}, ${nodesCopy[2].toFixed(4)})`);
            }
          }

          setDeformedNodes(nodesCopy);
        }

        lastFrameTimeRef.current = timestamp;
      }

      animationFrameRef.current = requestAnimationFrame(animate);
    };

    lastFrameTimeRef.current = performance.now();
    animationFrameRef.current = requestAnimationFrame(animate);

    return () => {
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
    };
  }, [isPlaying, fps]);

  // Process loaded data
  const processLoadedData = useCallback((reader: WasmD3plotReader) => {
    readerRef.current = reader;

    const info = reader.get_mesh_info();
    setMeshInfo(info);
    setBoundingBox(reader.get_bounding_box() ?? null);
    setParts(reader.get_parts());
    setNodes(reader.get_nodes());
    setElements(reader.get_elements());

    const stateCount = reader.get_state_count();
    setFrameCount(stateCount);
    setCurrentFrame(0);

    // Create animation controller
    if (animControllerRef.current) {
      animControllerRef.current.free();
    }
    animControllerRef.current = new (getWasm().AnimationControllerWasm)(stateCount);

    // Load initial frame data
    if (stateCount > 0) {
      setDeformedNodes(new Float32Array(reader.get_deformed_nodes(0)));
    }
  }, []);

  // Actions
  const loadFile = useCallback(async (file: File) => {
    setIsLoading(true);
    setError(null);
    setProgress(0);

    try {
      const reader = await createReaderFromFile(file);
      processLoadedData(reader);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setIsLoading(false);
      setProgress(1);
    }
  }, [processLoadedData]);

  const loadFiles = useCallback(async (files: File[]) => {
    setIsLoading(true);
    setError(null);
    setProgress(0);

    try {
      console.log(`Loading ${files.length} d3plot file(s):`, files.map(f => f.name));
      const reader = await createReaderFromFiles(files);
      processLoadedData(reader);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setIsLoading(false);
      setProgress(1);
    }
  }, [processLoadedData]);

  const loadUrl = useCallback(async (url: string) => {
    setIsLoading(true);
    setError(null);
    setProgress(0);

    try {
      const reader = await createReaderFromUrl(url, (loaded, total) => {
        if (total > 0) {
          setProgress(loaded / total);
        }
      });
      processLoadedData(reader);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setIsLoading(false);
      setProgress(1);
    }
  }, [processLoadedData]);

  const loadBuffer = useCallback(async (buffer: ArrayBuffer) => {
    setIsLoading(true);
    setError(null);
    setProgress(0);

    try {
      const reader = await createReaderFromBuffer(buffer);
      processLoadedData(reader);
    } catch (err) {
      setError(err instanceof Error ? err : new Error(String(err)));
    } finally {
      setIsLoading(false);
      setProgress(1);
    }
  }, [processLoadedData]);

  const reset = useCallback(() => {
    if (animationFrameRef.current) {
      cancelAnimationFrame(animationFrameRef.current);
    }
    readerRef.current?.free();
    animControllerRef.current?.free();
    readerRef.current = null;
    animControllerRef.current = null;

    setMeshInfo(null);
    setBoundingBox(null);
    setParts([]);
    setNodes(null);
    setElements(null);
    setCurrentFrame(0);
    setFrameCount(0);
    setIsPlaying(false);
    setScalars(null);
    setDeformedNodes(null);
    setError(null);
    setProgress(0);
  }, []);

  // Animation controls
  const play = useCallback(() => {
    animControllerRef.current?.play();
    setIsPlaying(true);
  }, []);

  const pause = useCallback(() => {
    animControllerRef.current?.pause();
    setIsPlaying(false);
  }, []);

  const stop = useCallback(() => {
    animControllerRef.current?.stop();
    setIsPlaying(false);
    setCurrentFrame(0);
    if (readerRef.current) {
      setDeformedNodes(new Float32Array(readerRef.current.get_deformed_nodes(0)));
    }
  }, []);

  const nextFrame = useCallback(() => {
    if (animControllerRef.current && readerRef.current) {
      animControllerRef.current.next_frame();
      const frame = animControllerRef.current.current_frame;
      const newNodes = readerRef.current.get_deformed_nodes(frame);
      if (newNodes.length === 0) {
        console.error(`[nextFrame] Frame ${frame}: No valid data, reverting`);
        animControllerRef.current.prev_frame();
        return;
      }
      setCurrentFrame(frame);
      setDeformedNodes(new Float32Array(newNodes));
    }
  }, []);

  const prevFrame = useCallback(() => {
    if (animControllerRef.current && readerRef.current) {
      animControllerRef.current.prev_frame();
      const frame = animControllerRef.current.current_frame;
      const newNodes = readerRef.current.get_deformed_nodes(frame);
      if (newNodes.length === 0) {
        console.error(`[prevFrame] Frame ${frame}: No valid data, reverting`);
        animControllerRef.current.next_frame();
        return;
      }
      setCurrentFrame(frame);
      setDeformedNodes(new Float32Array(newNodes));
    }
  }, []);

  const setFrame = useCallback((frame: number) => {
    if (animControllerRef.current && readerRef.current) {
      animControllerRef.current.set_frame(frame);
      const newNodes = readerRef.current.get_deformed_nodes(frame);

      // Check for empty array (invalid/missing state)
      if (newNodes.length === 0) {
        console.error(`[setFrame] Frame ${frame}: No valid data available`);
        // Don't update deformedNodes - keep current view
        return;
      }

      setCurrentFrame(frame);

      // Debug logging for frame change
      const len = newNodes.length;
      let minVal = Infinity, maxVal = -Infinity;
      let nanCount = 0, infCount = 0;
      for (let i = 0; i < len; i++) {
        const v = newNodes[i];
        if (isNaN(v)) nanCount++;
        else if (!isFinite(v)) infCount++;
        else {
          if (v < minVal) minVal = v;
          if (v > maxVal) maxVal = v;
        }
      }
      console.log(`[setFrame] Frame ${frame}: len=${len}, range=[${minVal.toFixed(2)}, ${maxVal.toFixed(2)}], NaN=${nanCount}, Inf=${infCount}`);
      if (len >= 3) {
        console.log(`[setFrame] Frame ${frame} node0: (${newNodes[0].toFixed(4)}, ${newNodes[1].toFixed(4)}, ${newNodes[2].toFixed(4)})`);
      }

      setDeformedNodes(new Float32Array(newNodes));
    }
  }, []);

  const setFps = useCallback((newFps: number) => {
    if (animControllerRef.current) {
      animControllerRef.current.fps = newFps;
    }
    setFpsState(newFps);
  }, []);

  // Data access
  const getDisplacements = useCallback((frame: number) => {
    return readerRef.current?.get_displacements(frame) ?? null;
  }, []);

  const getShellData = useCallback((frame: number) => {
    return readerRef.current?.get_shell_data(frame) ?? null;
  }, []);

  const getSolidData = useCallback((frame: number) => {
    return readerRef.current?.get_solid_data(frame) ?? null;
  }, []);

  const getDeformedNodesForFrame = useCallback((frame: number) => {
    return readerRef.current?.get_deformed_nodes(frame) ?? null;
  }, []);

  const getDisplacementMagnitude = useCallback((frame: number) => {
    return readerRef.current?.get_displacement_magnitude(frame) ?? null;
  }, []);

  const getVonMisesStress = useCallback((frame: number) => {
    return readerRef.current?.get_von_mises_stress(frame) ?? null;
  }, []);

  const getPlasticStrain = useCallback((frame: number) => {
    return readerRef.current?.get_plastic_strain(frame) ?? null;
  }, []);

  const state: ViewerState = {
    isInitialized,
    isLoading,
    error,
    progress,
    meshInfo,
    boundingBox,
    parts,
    nodes,
    elements,
    currentFrame,
    frameCount,
    isPlaying,
    fps,
    scalars,
    deformedNodes,
  };

  const actions: ViewerActions = {
    loadFile,
    loadFiles,
    loadUrl,
    loadBuffer,
    reset,
    play,
    pause,
    stop,
    nextFrame,
    prevFrame,
    setFrame,
    setFps,
    getDisplacements,
    getShellData,
    getSolidData,
    getDeformedNodes: getDeformedNodesForFrame,
    getDisplacementMagnitude,
    getVonMisesStress,
    getPlasticStrain,
  };

  return [state, actions];
}

export default useWasmViewer;
