/**
 * ViewportSyncContext - Multi-viewport synchronization system
 *
 * Provides synchronized camera, frame, and visibility state across multiple viewports.
 */

import React, { createContext, useContext, useCallback, useReducer, useMemo } from 'react';

// ============================================================================
// Types
// ============================================================================

/** Camera state for a viewport */
export interface CameraState {
  /** Camera position */
  position: [number, number, number];
  /** Camera target (look-at point) */
  target: [number, number, number];
  /** Camera up vector */
  up: [number, number, number];
  /** Field of view in degrees */
  fov: number;
  /** Near clip plane */
  near: number;
  /** Far clip plane */
  far: number;
}

/** Synchronization mode */
export type SyncMode = 'none' | 'camera' | 'frame' | 'all';

/** Individual viewport state */
export interface ViewportState {
  id: string;
  /** Associated model ID (for multi-model support) */
  modelId: string | null;
  /** Local camera state (used when not synced) */
  localCamera: CameraState;
  /** Local frame index (used when not synced) */
  localFrame: number;
  /** Local part visibility */
  localVisibility: Map<number, boolean>;
  /** Whether this viewport follows the master */
  followMaster: boolean;
}

/** Global sync state */
export interface SyncState {
  /** Current sync mode */
  mode: SyncMode;
  /** Master viewport ID (the one being controlled) */
  masterId: string | null;
  /** Shared camera state */
  sharedCamera: CameraState;
  /** Shared frame index */
  sharedFrame: number;
  /** Shared visibility state */
  sharedVisibility: Map<number, boolean>;
  /** All registered viewports */
  viewports: Map<string, ViewportState>;
}

/** Context actions */
export interface SyncActions {
  /** Register a new viewport */
  registerViewport: (id: string, modelId?: string) => void;
  /** Unregister a viewport */
  unregisterViewport: (id: string) => void;
  /** Set the master viewport */
  setMaster: (id: string | null) => void;
  /** Set sync mode */
  setSyncMode: (mode: SyncMode) => void;
  /** Update shared camera */
  updateCamera: (camera: Partial<CameraState>, fromViewport?: string) => void;
  /** Update shared frame */
  updateFrame: (frame: number, fromViewport?: string) => void;
  /** Update shared visibility */
  updateVisibility: (partId: number, visible: boolean, fromViewport?: string) => void;
  /** Update all visibility */
  updateAllVisibility: (visibility: Map<number, boolean>, fromViewport?: string) => void;
  /** Set viewport to follow/unfollow master */
  setViewportFollow: (id: string, follow: boolean) => void;
  /** Update local viewport state (when not synced) */
  updateLocalCamera: (id: string, camera: Partial<CameraState>) => void;
  updateLocalFrame: (id: string, frame: number) => void;
  updateLocalVisibility: (id: string, partId: number, visible: boolean) => void;
}

export type ViewportSyncContextValue = [SyncState, SyncActions];

// ============================================================================
// Default Values
// ============================================================================

const defaultCamera: CameraState = {
  position: [0, 0, 5],
  target: [0, 0, 0],
  up: [0, 1, 0],
  fov: 45,
  near: 0.1,
  far: 1000,
};

const initialState: SyncState = {
  mode: 'camera',
  masterId: null,
  sharedCamera: defaultCamera,
  sharedFrame: 0,
  sharedVisibility: new Map(),
  viewports: new Map(),
};

// ============================================================================
// Reducer
// ============================================================================

type Action =
  | { type: 'REGISTER_VIEWPORT'; id: string; modelId: string | null }
  | { type: 'UNREGISTER_VIEWPORT'; id: string }
  | { type: 'SET_MASTER'; id: string | null }
  | { type: 'SET_SYNC_MODE'; mode: SyncMode }
  | { type: 'UPDATE_CAMERA'; camera: Partial<CameraState>; fromViewport?: string }
  | { type: 'UPDATE_FRAME'; frame: number; fromViewport?: string }
  | { type: 'UPDATE_VISIBILITY'; partId: number; visible: boolean }
  | { type: 'UPDATE_ALL_VISIBILITY'; visibility: Map<number, boolean> }
  | { type: 'SET_VIEWPORT_FOLLOW'; id: string; follow: boolean }
  | { type: 'UPDATE_LOCAL_CAMERA'; id: string; camera: Partial<CameraState> }
  | { type: 'UPDATE_LOCAL_FRAME'; id: string; frame: number }
  | { type: 'UPDATE_LOCAL_VISIBILITY'; id: string; partId: number; visible: boolean };

function reducer(state: SyncState, action: Action): SyncState {
  switch (action.type) {
    case 'REGISTER_VIEWPORT': {
      const newViewports = new Map(state.viewports);
      newViewports.set(action.id, {
        id: action.id,
        modelId: action.modelId,
        localCamera: { ...defaultCamera },
        localFrame: 0,
        localVisibility: new Map(),
        followMaster: true,
      });

      // If this is the first viewport, make it master
      const masterId = state.masterId ?? action.id;

      return {
        ...state,
        viewports: newViewports,
        masterId,
      };
    }

    case 'UNREGISTER_VIEWPORT': {
      const newViewports = new Map(state.viewports);
      newViewports.delete(action.id);

      // If master was removed, pick a new one
      let masterId = state.masterId;
      if (masterId === action.id) {
        const remaining = Array.from(newViewports.keys());
        masterId = remaining.length > 0 ? remaining[0] : null;
      }

      return {
        ...state,
        viewports: newViewports,
        masterId,
      };
    }

    case 'SET_MASTER':
      return {
        ...state,
        masterId: action.id,
      };

    case 'SET_SYNC_MODE':
      return {
        ...state,
        mode: action.mode,
      };

    case 'UPDATE_CAMERA': {
      // Only update if from master or no specific viewport
      if (action.fromViewport && action.fromViewport !== state.masterId) {
        // Update local camera for non-master viewport
        const viewport = state.viewports.get(action.fromViewport);
        if (viewport && !viewport.followMaster) {
          const newViewports = new Map(state.viewports);
          newViewports.set(action.fromViewport, {
            ...viewport,
            localCamera: { ...viewport.localCamera, ...action.camera },
          });
          return { ...state, viewports: newViewports };
        }
        return state;
      }

      return {
        ...state,
        sharedCamera: { ...state.sharedCamera, ...action.camera },
      };
    }

    case 'UPDATE_FRAME': {
      if (action.fromViewport && action.fromViewport !== state.masterId) {
        const viewport = state.viewports.get(action.fromViewport);
        if (viewport && !viewport.followMaster) {
          const newViewports = new Map(state.viewports);
          newViewports.set(action.fromViewport, {
            ...viewport,
            localFrame: action.frame,
          });
          return { ...state, viewports: newViewports };
        }
        return state;
      }

      return {
        ...state,
        sharedFrame: action.frame,
      };
    }

    case 'UPDATE_VISIBILITY': {
      const newVisibility = new Map(state.sharedVisibility);
      newVisibility.set(action.partId, action.visible);
      return {
        ...state,
        sharedVisibility: newVisibility,
      };
    }

    case 'UPDATE_ALL_VISIBILITY':
      return {
        ...state,
        sharedVisibility: new Map(action.visibility),
      };

    case 'SET_VIEWPORT_FOLLOW': {
      const viewport = state.viewports.get(action.id);
      if (!viewport) return state;

      const newViewports = new Map(state.viewports);
      newViewports.set(action.id, {
        ...viewport,
        followMaster: action.follow,
        // Sync local state when starting to follow
        localCamera: action.follow ? state.sharedCamera : viewport.localCamera,
        localFrame: action.follow ? state.sharedFrame : viewport.localFrame,
      });

      return {
        ...state,
        viewports: newViewports,
      };
    }

    case 'UPDATE_LOCAL_CAMERA': {
      const viewport = state.viewports.get(action.id);
      if (!viewport) return state;

      const newViewports = new Map(state.viewports);
      newViewports.set(action.id, {
        ...viewport,
        localCamera: { ...viewport.localCamera, ...action.camera },
      });

      return {
        ...state,
        viewports: newViewports,
      };
    }

    case 'UPDATE_LOCAL_FRAME': {
      const viewport = state.viewports.get(action.id);
      if (!viewport) return state;

      const newViewports = new Map(state.viewports);
      newViewports.set(action.id, {
        ...viewport,
        localFrame: action.frame,
      });

      return {
        ...state,
        viewports: newViewports,
      };
    }

    case 'UPDATE_LOCAL_VISIBILITY': {
      const viewport = state.viewports.get(action.id);
      if (!viewport) return state;

      const newVisibility = new Map(viewport.localVisibility);
      newVisibility.set(action.partId, action.visible);

      const newViewports = new Map(state.viewports);
      newViewports.set(action.id, {
        ...viewport,
        localVisibility: newVisibility,
      });

      return {
        ...state,
        viewports: newViewports,
      };
    }

    default:
      return state;
  }
}

// ============================================================================
// Context
// ============================================================================

const ViewportSyncContext = createContext<ViewportSyncContextValue | null>(null);

export interface ViewportSyncProviderProps {
  children: React.ReactNode;
  /** Initial sync mode */
  initialMode?: SyncMode;
}

/**
 * Provider for viewport synchronization
 */
export function ViewportSyncProvider({
  children,
  initialMode = 'camera',
}: ViewportSyncProviderProps) {
  const [state, dispatch] = useReducer(reducer, {
    ...initialState,
    mode: initialMode,
  });

  const actions = useMemo<SyncActions>(
    () => ({
      registerViewport: (id: string, modelId?: string) => {
        dispatch({ type: 'REGISTER_VIEWPORT', id, modelId: modelId ?? null });
      },
      unregisterViewport: (id: string) => {
        dispatch({ type: 'UNREGISTER_VIEWPORT', id });
      },
      setMaster: (id: string | null) => {
        dispatch({ type: 'SET_MASTER', id });
      },
      setSyncMode: (mode: SyncMode) => {
        dispatch({ type: 'SET_SYNC_MODE', mode });
      },
      updateCamera: (camera: Partial<CameraState>, fromViewport?: string) => {
        dispatch({ type: 'UPDATE_CAMERA', camera, fromViewport });
      },
      updateFrame: (frame: number, fromViewport?: string) => {
        dispatch({ type: 'UPDATE_FRAME', frame, fromViewport });
      },
      updateVisibility: (partId: number, visible: boolean) => {
        dispatch({ type: 'UPDATE_VISIBILITY', partId, visible });
      },
      updateAllVisibility: (visibility: Map<number, boolean>) => {
        dispatch({ type: 'UPDATE_ALL_VISIBILITY', visibility });
      },
      setViewportFollow: (id: string, follow: boolean) => {
        dispatch({ type: 'SET_VIEWPORT_FOLLOW', id, follow });
      },
      updateLocalCamera: (id: string, camera: Partial<CameraState>) => {
        dispatch({ type: 'UPDATE_LOCAL_CAMERA', id, camera });
      },
      updateLocalFrame: (id: string, frame: number) => {
        dispatch({ type: 'UPDATE_LOCAL_FRAME', id, frame });
      },
      updateLocalVisibility: (id: string, partId: number, visible: boolean) => {
        dispatch({ type: 'UPDATE_LOCAL_VISIBILITY', id, partId, visible });
      },
    }),
    []
  );

  const value = useMemo<ViewportSyncContextValue>(() => [state, actions], [state, actions]);

  return <ViewportSyncContext.Provider value={value}>{children}</ViewportSyncContext.Provider>;
}

/**
 * Hook to access viewport sync context
 */
export function useViewportSync(): ViewportSyncContextValue {
  const context = useContext(ViewportSyncContext);
  if (!context) {
    throw new Error('useViewportSync must be used within a ViewportSyncProvider');
  }
  return context;
}

/**
 * Hook for individual viewport to get its effective state
 */
export function useViewportState(viewportId: string) {
  const [state, actions] = useViewportSync();

  const viewport = state.viewports.get(viewportId);
  const isMaster = state.masterId === viewportId;
  const shouldSync = viewport?.followMaster ?? true;

  // Determine effective camera based on sync mode
  const effectiveCamera = useMemo(() => {
    if (state.mode === 'none' || !shouldSync) {
      return viewport?.localCamera ?? state.sharedCamera;
    }
    if (state.mode === 'camera' || state.mode === 'all') {
      return state.sharedCamera;
    }
    return viewport?.localCamera ?? state.sharedCamera;
  }, [state.mode, state.sharedCamera, viewport?.localCamera, shouldSync]);

  // Determine effective frame based on sync mode
  const effectiveFrame = useMemo(() => {
    if (state.mode === 'none' || !shouldSync) {
      return viewport?.localFrame ?? state.sharedFrame;
    }
    if (state.mode === 'frame' || state.mode === 'all') {
      return state.sharedFrame;
    }
    return viewport?.localFrame ?? state.sharedFrame;
  }, [state.mode, state.sharedFrame, viewport?.localFrame, shouldSync]);

  // Determine effective visibility based on sync mode
  const effectiveVisibility = useMemo(() => {
    if (state.mode === 'none' || !shouldSync) {
      return viewport?.localVisibility ?? state.sharedVisibility;
    }
    if (state.mode === 'all') {
      return state.sharedVisibility;
    }
    return viewport?.localVisibility ?? state.sharedVisibility;
  }, [state.mode, state.sharedVisibility, viewport?.localVisibility, shouldSync]);

  // Callbacks for this viewport
  const setCamera = useCallback(
    (camera: Partial<CameraState>) => {
      actions.updateCamera(camera, viewportId);
    },
    [actions, viewportId]
  );

  const setFrame = useCallback(
    (frame: number) => {
      actions.updateFrame(frame, viewportId);
    },
    [actions, viewportId]
  );

  const setVisibility = useCallback(
    (partId: number, visible: boolean) => {
      if (shouldSync && state.mode === 'all') {
        actions.updateVisibility(partId, visible);
      } else {
        actions.updateLocalVisibility(viewportId, partId, visible);
      }
    },
    [actions, viewportId, shouldSync, state.mode]
  );

  return {
    viewport,
    isMaster,
    shouldSync,
    effectiveCamera,
    effectiveFrame,
    effectiveVisibility,
    setCamera,
    setFrame,
    setVisibility,
    setFollow: (follow: boolean) => actions.setViewportFollow(viewportId, follow),
    makeMaster: () => actions.setMaster(viewportId),
  };
}

export default ViewportSyncContext;
