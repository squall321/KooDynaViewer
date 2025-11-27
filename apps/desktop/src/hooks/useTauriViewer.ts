/**
 * useTauriViewer Hook
 *
 * React hook for managing d3plot viewer state with Tauri backend
 */

import { useState, useCallback, useRef, useEffect } from 'react';
import * as commands from '../tauri/commands';
import type { MeshInfo, PartInfo, BoundingBox } from '../tauri/commands';

// ============================================================================
// Types
// ============================================================================

export interface ViewerState {
  /** Is a file currently loaded */
  isLoaded: boolean;
  /** Is currently loading a file */
  isLoading: boolean;
  /** Loading progress (0-1) */
  progress: number;
  /** Loading error */
  error: Error | null;
  /** Loaded file path */
  filePath: string | null;
  /** Mesh information */
  meshInfo: MeshInfo | null;
  /** Parts list */
  parts: PartInfo[];
  /** Bounding box */
  boundingBox: BoundingBox | null;
  /** Node coordinates */
  nodes: Float32Array | null;
  /** Element connectivity */
  elements: Uint32Array | null;
  /** Element part IDs */
  elementPartIds: Uint32Array | null;
  /** Deformed nodes for current frame */
  deformedNodes: Float32Array | null;
  /** Total frame count */
  frameCount: number;
  /** Current frame index */
  currentFrame: number;
  /** Is animation playing */
  isPlaying: boolean;
  /** Playback FPS */
  fps: number;
}

export interface ViewerActions {
  /** Open file dialog and load selected file */
  openFile: () => Promise<void>;
  /** Load file from path */
  loadFile: (filePath: string) => Promise<void>;
  /** Close current file */
  closeFile: () => void;
  /** Reset viewer state */
  reset: () => void;
  /** Set current frame */
  setFrame: (frame: number) => void;
  /** Go to next frame */
  nextFrame: () => void;
  /** Go to previous frame */
  prevFrame: () => void;
  /** Start playback */
  play: () => void;
  /** Pause playback */
  pause: () => void;
  /** Stop playback and go to first frame */
  stop: () => void;
  /** Set playback FPS */
  setFps: (fps: number) => void;
  /** Get displacements for a frame */
  getDisplacements: (frame: number) => Promise<Float32Array | null>;
  /** Get Von Mises stress for a frame */
  getVonMisesStress: (frame: number) => Promise<Float32Array | null>;
  /** Get plastic strain for a frame */
  getPlasticStrain: (frame: number) => Promise<Float32Array | null>;
  /** Export to OBJ */
  exportObj: (filePath: string) => Promise<void>;
  /** Export to STL */
  exportStl: (filePath: string) => Promise<void>;
  /** Export to CSV */
  exportCsv: (filePath: string, variable: string) => Promise<void>;
}

export type UseTauriViewerResult = [ViewerState, ViewerActions];

// ============================================================================
// Initial State
// ============================================================================

const initialState: ViewerState = {
  isLoaded: false,
  isLoading: false,
  progress: 0,
  error: null,
  filePath: null,
  meshInfo: null,
  parts: [],
  boundingBox: null,
  nodes: null,
  elements: null,
  elementPartIds: null,
  deformedNodes: null,
  frameCount: 0,
  currentFrame: 0,
  isPlaying: false,
  fps: 30,
};

// ============================================================================
// Hook Implementation
// ============================================================================

export function useTauriViewer(): UseTauriViewerResult {
  const [state, setState] = useState<ViewerState>(initialState);
  const animationRef = useRef<number | null>(null);
  const lastFrameTime = useRef<number>(0);

  // Animation loop
  useEffect(() => {
    if (!state.isPlaying || state.frameCount <= 1) {
      return;
    }

    const frameInterval = 1000 / state.fps;

    const animate = (time: number) => {
      if (time - lastFrameTime.current >= frameInterval) {
        lastFrameTime.current = time;
        setState((prev) => {
          const nextFrame = (prev.currentFrame + 1) % prev.frameCount;
          return { ...prev, currentFrame: nextFrame };
        });
      }
      animationRef.current = requestAnimationFrame(animate);
    };

    animationRef.current = requestAnimationFrame(animate);

    return () => {
      if (animationRef.current !== null) {
        cancelAnimationFrame(animationRef.current);
      }
    };
  }, [state.isPlaying, state.fps, state.frameCount]);

  // Update deformed nodes when frame changes
  useEffect(() => {
    if (!state.isLoaded || state.frameCount === 0) {
      return;
    }

    let cancelled = false;

    const updateDeformedNodes = async () => {
      try {
        const deformed = await commands.getDeformedNodes(state.currentFrame);
        if (!cancelled) {
          setState((prev) => ({ ...prev, deformedNodes: deformed }));
        }
      } catch (err) {
        console.error('Failed to get deformed nodes:', err);
      }
    };

    updateDeformedNodes();

    return () => {
      cancelled = true;
    };
  }, [state.isLoaded, state.currentFrame, state.frameCount]);

  // Open file dialog
  const openFile = useCallback(async () => {
    try {
      const filePath = await commands.openFileDialog();
      if (filePath) {
        await loadFileInternal(filePath);
      }
    } catch (err) {
      setState((prev) => ({
        ...prev,
        error: err instanceof Error ? err : new Error(String(err)),
        isLoading: false,
      }));
    }
  }, []);

  // Internal load file function
  const loadFileInternal = async (filePath: string) => {
    setState((prev) => ({
      ...prev,
      isLoading: true,
      progress: 0,
      error: null,
    }));

    try {
      // Load the file
      setState((prev) => ({ ...prev, progress: 0.1 }));
      const meshInfo = await commands.loadD3plot(filePath);

      setState((prev) => ({ ...prev, progress: 0.3 }));

      // Get mesh data
      const [nodes, elements, elementPartIds, parts, boundingBox, frameCount] = await Promise.all([
        commands.getNodes(),
        commands.getElements(),
        commands.getElementPartIds(),
        commands.getParts(),
        commands.getBoundingBox(),
        commands.getStateCount(),
      ]);

      setState((prev) => ({ ...prev, progress: 0.7 }));

      // Get initial deformed nodes
      let deformedNodes: Float32Array | null = null;
      if (frameCount > 0) {
        deformedNodes = await commands.getDeformedNodes(0);
      }

      setState((prev) => ({ ...prev, progress: 1.0 }));

      setState({
        isLoaded: true,
        isLoading: false,
        progress: 1,
        error: null,
        filePath,
        meshInfo,
        parts,
        boundingBox,
        nodes,
        elements,
        elementPartIds,
        deformedNodes,
        frameCount,
        currentFrame: 0,
        isPlaying: false,
        fps: 30,
      });
    } catch (err) {
      setState((prev) => ({
        ...prev,
        isLoading: false,
        error: err instanceof Error ? err : new Error(String(err)),
      }));
    }
  };

  // Load file from path
  const loadFile = useCallback(async (filePath: string) => {
    await loadFileInternal(filePath);
  }, []);

  // Close file
  const closeFile = useCallback(() => {
    commands.closeFile().catch(console.error);
    setState(initialState);
  }, []);

  // Reset viewer
  const reset = useCallback(() => {
    if (animationRef.current !== null) {
      cancelAnimationFrame(animationRef.current);
    }
    commands.closeFile().catch(console.error);
    setState(initialState);
  }, []);

  // Frame navigation
  const setFrame = useCallback((frame: number) => {
    setState((prev) => ({
      ...prev,
      currentFrame: Math.max(0, Math.min(frame, prev.frameCount - 1)),
    }));
  }, []);

  const nextFrame = useCallback(() => {
    setState((prev) => ({
      ...prev,
      currentFrame: (prev.currentFrame + 1) % prev.frameCount,
    }));
  }, []);

  const prevFrame = useCallback(() => {
    setState((prev) => ({
      ...prev,
      currentFrame: prev.currentFrame > 0 ? prev.currentFrame - 1 : prev.frameCount - 1,
    }));
  }, []);

  // Playback controls
  const play = useCallback(() => {
    setState((prev) => ({ ...prev, isPlaying: true }));
  }, []);

  const pause = useCallback(() => {
    setState((prev) => ({ ...prev, isPlaying: false }));
  }, []);

  const stop = useCallback(() => {
    setState((prev) => ({ ...prev, isPlaying: false, currentFrame: 0 }));
  }, []);

  const setFps = useCallback((fps: number) => {
    setState((prev) => ({ ...prev, fps: Math.max(1, Math.min(fps, 120)) }));
  }, []);

  // Data getters
  const getDisplacements = useCallback(
    async (frame: number): Promise<Float32Array | null> => {
      if (!state.isLoaded) return null;
      try {
        return await commands.getDisplacements(frame);
      } catch (err) {
        console.error('Failed to get displacements:', err);
        return null;
      }
    },
    [state.isLoaded]
  );

  const getVonMisesStress = useCallback(
    async (frame: number): Promise<Float32Array | null> => {
      if (!state.isLoaded) return null;
      try {
        return await commands.getVonMisesStress(frame);
      } catch (err) {
        console.error('Failed to get Von Mises stress:', err);
        return null;
      }
    },
    [state.isLoaded]
  );

  const getPlasticStrain = useCallback(
    async (frame: number): Promise<Float32Array | null> => {
      if (!state.isLoaded) return null;
      try {
        return await commands.getPlasticStrain(frame);
      } catch (err) {
        console.error('Failed to get plastic strain:', err);
        return null;
      }
    },
    [state.isLoaded]
  );

  // Export functions
  const exportObj = useCallback(
    async (filePath: string) => {
      if (!state.isLoaded) return;
      await commands.exportToObj(filePath, state.currentFrame);
    },
    [state.isLoaded, state.currentFrame]
  );

  const exportStl = useCallback(
    async (filePath: string) => {
      if (!state.isLoaded) return;
      await commands.exportToStl(filePath, state.currentFrame);
    },
    [state.isLoaded, state.currentFrame]
  );

  const exportCsv = useCallback(
    async (filePath: string, variable: string) => {
      if (!state.isLoaded) return;
      await commands.exportToCsv(filePath, variable, state.currentFrame);
    },
    [state.isLoaded, state.currentFrame]
  );

  const actions: ViewerActions = {
    openFile,
    loadFile,
    closeFile,
    reset,
    setFrame,
    nextFrame,
    prevFrame,
    play,
    pause,
    stop,
    setFps,
    getDisplacements,
    getVonMisesStress,
    getPlasticStrain,
    exportObj,
    exportStl,
    exportCsv,
  };

  return [state, actions];
}
