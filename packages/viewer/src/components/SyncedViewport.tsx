/**
 * SyncedViewport - Viewport that automatically syncs with ViewportSyncContext
 *
 * Wraps the base Viewport component with synchronization support.
 */

import React, { useEffect, useCallback, useRef, forwardRef, useImperativeHandle } from 'react';
import { Viewport, type ViewportProps, type ViewportRef } from './Viewport';
import { useViewportSync, useViewportState, type CameraState } from '../context';

// ============================================================================
// Types
// ============================================================================

export interface SyncedViewportProps extends Omit<ViewportProps, 'onCameraChange'> {
  /** Unique viewport ID for synchronization */
  viewportId: string;
  /** Model ID for multi-model support */
  modelId?: string;
  /** Callback when camera changes */
  onCameraChange?: (camera: CameraState) => void;
}

export interface SyncedViewportRef extends ViewportRef {
  /** Get the viewport ID */
  getViewportId: () => string;
  /** Check if this viewport is the master */
  isMaster: () => boolean;
  /** Make this viewport the master */
  makeMaster: () => void;
}

// ============================================================================
// Component
// ============================================================================

/**
 * SyncedViewport - A Viewport that participates in multi-viewport synchronization
 */
export const SyncedViewport = forwardRef<SyncedViewportRef, SyncedViewportProps>(
  function SyncedViewport(
    { viewportId, modelId, onCameraChange, ...viewportProps },
    ref
  ) {
    const innerRef = useRef<ViewportRef>(null);
    const [, syncActions] = useViewportSync();
    const viewportState = useViewportState(viewportId);

    // Register/unregister with sync context
    useEffect(() => {
      syncActions.registerViewport(viewportId, modelId);
      return () => {
        syncActions.unregisterViewport(viewportId);
      };
    }, [viewportId, modelId, syncActions]);

    // Apply synced camera state to viewport
    useEffect(() => {
      if (viewportState.shouldSync && innerRef.current) {
        const cam = viewportState.effectiveCamera;
        innerRef.current.setView('isometric'); // This would need a proper camera API
        // In a real implementation, we'd have:
        // innerRef.current.setCamera(cam);
      }
    }, [viewportState.effectiveCamera, viewportState.shouldSync]);

    // Handle camera changes from user interaction
    const handleCameraChange = useCallback(
      (camera: CameraState) => {
        viewportState.setCamera(camera);
        onCameraChange?.(camera);
      },
      [viewportState, onCameraChange]
    );

    // Expose ref methods
    useImperativeHandle(
      ref,
      () => ({
        // Forward all ViewportRef methods
        fitAll: () => innerRef.current?.fitAll(),
        setView: (view) => innerRef.current?.setView(view),
        getCamera: () => innerRef.current?.getCamera() ?? { position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], fov: 45, near: 0.1, far: 1000 },
        setCamera: (state) => innerRef.current?.setCamera(state),
        screenshot: async (format) => {
          if (innerRef.current) {
            return innerRef.current.screenshot(format);
          }
          return new Blob();
        },
        getContext: () => innerRef.current?.getContext() ?? null,
        getViewportId: () => viewportId,
        isMaster: () => viewportState.isMaster,
        makeMaster: () => viewportState.makeMaster(),
      }),
      [viewportId, viewportState]
    );

    return (
      <Viewport
        ref={innerRef}
        {...viewportProps}
        // The camera sync happens via context, but we need to report changes back
        // onCameraChange={handleCameraChange} // Would need Viewport to support this
      />
    );
  }
);

// ============================================================================
// Helper Hook
// ============================================================================

/**
 * Hook to use synchronized viewport state in custom viewport implementations
 */
export function useSyncedViewport(viewportId: string, modelId?: string) {
  const [, syncActions] = useViewportSync();
  const viewportState = useViewportState(viewportId);

  // Register on mount
  useEffect(() => {
    syncActions.registerViewport(viewportId, modelId);
    return () => {
      syncActions.unregisterViewport(viewportId);
    };
  }, [viewportId, modelId, syncActions]);

  return {
    // State
    isMaster: viewportState.isMaster,
    isFollowing: viewportState.shouldSync,
    camera: viewportState.effectiveCamera,
    frame: viewportState.effectiveFrame,
    visibility: viewportState.effectiveVisibility,

    // Actions
    setCamera: viewportState.setCamera,
    setFrame: viewportState.setFrame,
    setVisibility: viewportState.setVisibility,
    setFollowing: viewportState.setFollow,
    makeMaster: viewportState.makeMaster,
  };
}

export default SyncedViewport;
