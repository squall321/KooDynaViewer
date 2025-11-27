/**
 * MultiViewport - Container for multiple synchronized viewports
 *
 * Supports various layouts (grid, split, tabs) with camera/frame synchronization.
 */

import React, { useState, useCallback, useEffect, useId, useMemo } from 'react';
import { ViewportSyncProvider, useViewportSync, useViewportState, type SyncMode } from '../context';

// ============================================================================
// Types
// ============================================================================

export type LayoutMode = 'single' | 'split-h' | 'split-v' | 'quad' | 'triple' | 'tabs';

export interface ViewportConfig {
  /** Unique ID for this viewport slot */
  id: string;
  /** Label displayed in the viewport header */
  label?: string;
  /** Model data associated with this viewport */
  modelId?: string;
  /** Render content for this viewport */
  children?: React.ReactNode;
}

export interface MultiViewportProps {
  /** Viewport configurations */
  viewports: ViewportConfig[];
  /** Layout mode */
  layout?: LayoutMode;
  /** On layout change */
  onLayoutChange?: (layout: LayoutMode) => void;
  /** Sync mode */
  syncMode?: SyncMode;
  /** On sync mode change */
  onSyncModeChange?: (mode: SyncMode) => void;
  /** Active viewport ID (for tabs) */
  activeViewport?: string;
  /** On active viewport change */
  onActiveViewportChange?: (id: string) => void;
  /** Show viewport headers */
  showHeaders?: boolean;
  /** Show layout controls */
  showControls?: boolean;
  /** Theme */
  theme?: 'light' | 'dark';
  /** Gap between viewports in pixels */
  gap?: number;
}

// ============================================================================
// Viewport Wrapper Component
// ============================================================================

interface ViewportWrapperProps {
  config: ViewportConfig;
  isActive: boolean;
  showHeader: boolean;
  onActivate: () => void;
  theme: 'light' | 'dark';
}

function ViewportWrapper({
  config,
  isActive,
  showHeader,
  onActivate,
  theme,
}: ViewportWrapperProps) {
  const [syncState, syncActions] = useViewportSync();
  const viewportState = useViewportState(config.id);

  // Register/unregister viewport
  useEffect(() => {
    syncActions.registerViewport(config.id, config.modelId);
    return () => {
      syncActions.unregisterViewport(config.id);
    };
  }, [config.id, config.modelId, syncActions]);

  const isDark = theme === 'dark';
  const isMaster = viewportState.isMaster;

  const styles = {
    container: {
      display: 'flex',
      flexDirection: 'column' as const,
      height: '100%',
      width: '100%',
      backgroundColor: isDark ? '#1a1a1a' : '#f5f5f5',
      border: `2px solid ${isActive ? '#4a9eff' : isMaster ? '#22c55e' : isDark ? '#333' : '#ddd'}`,
      borderRadius: '4px',
      overflow: 'hidden',
    },
    header: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      padding: '4px 8px',
      backgroundColor: isDark ? '#2d2d2d' : '#e5e5e5',
      borderBottom: `1px solid ${isDark ? '#444' : '#ccc'}`,
      fontSize: '11px',
      color: isDark ? '#e0e0e0' : '#333',
      minHeight: '24px',
    },
    headerLeft: {
      display: 'flex',
      alignItems: 'center',
      gap: '6px',
    },
    label: {
      fontWeight: 600,
    },
    badge: {
      padding: '1px 6px',
      borderRadius: '3px',
      fontSize: '10px',
      fontWeight: 500,
    },
    masterBadge: {
      backgroundColor: '#22c55e',
      color: '#fff',
    },
    syncBadge: {
      backgroundColor: isDark ? '#444' : '#ccc',
      color: isDark ? '#aaa' : '#666',
    },
    headerRight: {
      display: 'flex',
      alignItems: 'center',
      gap: '4px',
    },
    iconButton: {
      width: '20px',
      height: '20px',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      backgroundColor: 'transparent',
      border: 'none',
      borderRadius: '3px',
      cursor: 'pointer',
      color: isDark ? '#888' : '#666',
      fontSize: '12px',
    } as React.CSSProperties,
    content: {
      flex: 1,
      position: 'relative' as const,
      overflow: 'hidden',
    },
  };

  const handleMakeMaster = useCallback(() => {
    viewportState.makeMaster();
  }, [viewportState]);

  const handleToggleSync = useCallback(() => {
    viewportState.setFollow(!viewportState.shouldSync);
  }, [viewportState]);

  return (
    <div style={styles.container} onClick={onActivate}>
      {showHeader && (
        <div style={styles.header}>
          <div style={styles.headerLeft}>
            <span style={styles.label}>{config.label || config.id}</span>
            {isMaster && (
              <span style={{ ...styles.badge, ...styles.masterBadge }}>Master</span>
            )}
            {!isMaster && viewportState.shouldSync && (
              <span style={{ ...styles.badge, ...styles.syncBadge }}>Sync</span>
            )}
          </div>
          <div style={styles.headerRight}>
            {!isMaster && (
              <button
                style={styles.iconButton}
                onClick={(e) => {
                  e.stopPropagation();
                  handleMakeMaster();
                }}
                title="Make master"
              >
                👑
              </button>
            )}
            <button
              style={styles.iconButton}
              onClick={(e) => {
                e.stopPropagation();
                handleToggleSync();
              }}
              title={viewportState.shouldSync ? 'Unlink' : 'Link'}
            >
              {viewportState.shouldSync ? '🔗' : '🔓'}
            </button>
          </div>
        </div>
      )}
      <div style={styles.content}>{config.children}</div>
    </div>
  );
}

// ============================================================================
// Layout Components
// ============================================================================

interface LayoutContainerProps {
  viewports: ViewportConfig[];
  layout: LayoutMode;
  activeId: string | null;
  onActivate: (id: string) => void;
  showHeaders: boolean;
  theme: 'light' | 'dark';
  gap: number;
}

function LayoutContainer({
  viewports,
  layout,
  activeId,
  onActivate,
  showHeaders,
  theme,
  gap,
}: LayoutContainerProps) {
  const styles = {
    container: {
      display: 'flex',
      width: '100%',
      height: '100%',
      gap: `${gap}px`,
    },
    grid: {
      display: 'grid',
      width: '100%',
      height: '100%',
      gap: `${gap}px`,
    },
    cell: {
      minWidth: 0,
      minHeight: 0,
      overflow: 'hidden',
    },
  };

  // Get visible viewports based on layout
  const getVisibleViewports = () => {
    switch (layout) {
      case 'single':
        return viewports.slice(0, 1);
      case 'split-h':
      case 'split-v':
        return viewports.slice(0, 2);
      case 'triple':
        return viewports.slice(0, 3);
      case 'quad':
        return viewports.slice(0, 4);
      case 'tabs':
        return viewports;
      default:
        return viewports;
    }
  };

  const visibleViewports = getVisibleViewports();

  // Tab layout
  if (layout === 'tabs') {
    const activeViewport = viewports.find((v) => v.id === activeId) || viewports[0];
    return (
      <div style={{ ...styles.container, flexDirection: 'column' }}>
        {/* Tab bar */}
        <div
          style={{
            display: 'flex',
            gap: '2px',
            padding: '4px',
            backgroundColor: theme === 'dark' ? '#1a1a1a' : '#e5e5e5',
            borderBottom: `1px solid ${theme === 'dark' ? '#333' : '#ccc'}`,
          }}
        >
          {viewports.map((vp) => (
            <button
              key={vp.id}
              onClick={() => onActivate(vp.id)}
              style={{
                padding: '6px 12px',
                backgroundColor:
                  vp.id === activeId
                    ? theme === 'dark'
                      ? '#4a9eff'
                      : '#4a9eff'
                    : 'transparent',
                border: 'none',
                borderRadius: '4px',
                color: vp.id === activeId ? '#fff' : theme === 'dark' ? '#aaa' : '#666',
                fontSize: '12px',
                fontWeight: vp.id === activeId ? 600 : 400,
                cursor: 'pointer',
              }}
            >
              {vp.label || vp.id}
            </button>
          ))}
        </div>
        {/* Active viewport */}
        <div style={{ flex: 1 }}>
          {activeViewport && (
            <ViewportWrapper
              config={activeViewport}
              isActive={true}
              showHeader={showHeaders}
              onActivate={() => {}}
              theme={theme}
            />
          )}
        </div>
      </div>
    );
  }

  // Grid layouts
  const gridStyles: Record<string, React.CSSProperties> = {
    single: { gridTemplateColumns: '1fr', gridTemplateRows: '1fr' },
    'split-h': { gridTemplateColumns: '1fr 1fr', gridTemplateRows: '1fr' },
    'split-v': { gridTemplateColumns: '1fr', gridTemplateRows: '1fr 1fr' },
    triple: { gridTemplateColumns: '1fr 1fr', gridTemplateRows: '1fr 1fr' },
    quad: { gridTemplateColumns: '1fr 1fr', gridTemplateRows: '1fr 1fr' },
  };

  return (
    <div style={{ ...styles.grid, ...gridStyles[layout] }}>
      {visibleViewports.map((vp, index) => {
        // Triple layout: first viewport spans 2 rows
        const cellStyle: React.CSSProperties =
          layout === 'triple' && index === 0
            ? { ...styles.cell, gridRow: '1 / 3' }
            : styles.cell;

        return (
          <div key={vp.id} style={cellStyle}>
            <ViewportWrapper
              config={vp}
              isActive={vp.id === activeId}
              showHeader={showHeaders}
              onActivate={() => onActivate(vp.id)}
              theme={theme}
            />
          </div>
        );
      })}
    </div>
  );
}

// ============================================================================
// Control Panel
// ============================================================================

interface ControlPanelProps {
  layout: LayoutMode;
  onLayoutChange: (layout: LayoutMode) => void;
  syncMode: SyncMode;
  onSyncModeChange: (mode: SyncMode) => void;
  theme: 'light' | 'dark';
}

function ControlPanel({
  layout,
  onLayoutChange,
  syncMode,
  onSyncModeChange,
  theme,
}: ControlPanelProps) {
  const isDark = theme === 'dark';

  const styles = {
    container: {
      display: 'flex',
      alignItems: 'center',
      gap: '12px',
      padding: '8px 12px',
      backgroundColor: isDark ? '#2d2d2d' : '#f0f0f0',
      borderBottom: `1px solid ${isDark ? '#444' : '#ddd'}`,
      fontSize: '12px',
    },
    group: {
      display: 'flex',
      alignItems: 'center',
      gap: '4px',
    },
    label: {
      color: isDark ? '#888' : '#666',
      marginRight: '4px',
    },
    button: (active: boolean) =>
      ({
        padding: '4px 8px',
        backgroundColor: active ? '#4a9eff' : isDark ? '#444' : '#ddd',
        border: 'none',
        borderRadius: '4px',
        color: active ? '#fff' : isDark ? '#e0e0e0' : '#333',
        fontSize: '11px',
        cursor: 'pointer',
      }) as React.CSSProperties,
  };

  const layouts: { value: LayoutMode; label: string; icon: string }[] = [
    { value: 'single', label: 'Single', icon: '▢' },
    { value: 'split-h', label: 'Split H', icon: '▯▯' },
    { value: 'split-v', label: 'Split V', icon: '▭' },
    { value: 'quad', label: 'Quad', icon: '⊞' },
    { value: 'tabs', label: 'Tabs', icon: '⊟' },
  ];

  const syncModes: { value: SyncMode; label: string }[] = [
    { value: 'none', label: 'None' },
    { value: 'camera', label: 'Camera' },
    { value: 'frame', label: 'Frame' },
    { value: 'all', label: 'All' },
  ];

  return (
    <div style={styles.container}>
      <div style={styles.group}>
        <span style={styles.label}>Layout:</span>
        {layouts.map((l) => (
          <button
            key={l.value}
            style={styles.button(layout === l.value)}
            onClick={() => onLayoutChange(l.value)}
            title={l.label}
          >
            {l.icon}
          </button>
        ))}
      </div>
      <div style={styles.group}>
        <span style={styles.label}>Sync:</span>
        {syncModes.map((m) => (
          <button
            key={m.value}
            style={styles.button(syncMode === m.value)}
            onClick={() => onSyncModeChange(m.value)}
          >
            {m.label}
          </button>
        ))}
      </div>
    </div>
  );
}

// ============================================================================
// Main Component
// ============================================================================

/**
 * MultiViewport - Container for multiple synchronized viewports
 */
export function MultiViewport({
  viewports,
  layout: controlledLayout,
  onLayoutChange,
  syncMode: controlledSyncMode,
  onSyncModeChange,
  activeViewport: controlledActive,
  onActiveViewportChange,
  showHeaders = true,
  showControls = true,
  theme = 'dark',
  gap = 4,
}: MultiViewportProps) {
  // Internal state for uncontrolled mode
  const [internalLayout, setInternalLayout] = useState<LayoutMode>('single');
  const [internalSyncMode, setInternalSyncMode] = useState<SyncMode>('camera');
  const [internalActive, setInternalActive] = useState<string | null>(null);

  // Use controlled or internal state
  const layout = controlledLayout ?? internalLayout;
  const syncMode = controlledSyncMode ?? internalSyncMode;
  const activeId = controlledActive ?? internalActive ?? viewports[0]?.id ?? null;

  const handleLayoutChange = useCallback(
    (newLayout: LayoutMode) => {
      if (onLayoutChange) {
        onLayoutChange(newLayout);
      } else {
        setInternalLayout(newLayout);
      }
    },
    [onLayoutChange]
  );

  const handleSyncModeChange = useCallback(
    (newMode: SyncMode) => {
      if (onSyncModeChange) {
        onSyncModeChange(newMode);
      } else {
        setInternalSyncMode(newMode);
      }
    },
    [onSyncModeChange]
  );

  const handleActivate = useCallback(
    (id: string) => {
      if (onActiveViewportChange) {
        onActiveViewportChange(id);
      } else {
        setInternalActive(id);
      }
    },
    [onActiveViewportChange]
  );

  const isDark = theme === 'dark';

  return (
    <ViewportSyncProvider initialMode={syncMode}>
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          width: '100%',
          height: '100%',
          backgroundColor: isDark ? '#1a1a1a' : '#f5f5f5',
        }}
      >
        {showControls && (
          <ControlPanel
            layout={layout}
            onLayoutChange={handleLayoutChange}
            syncMode={syncMode}
            onSyncModeChange={handleSyncModeChange}
            theme={theme}
          />
        )}
        <div style={{ flex: 1, padding: `${gap}px`, overflow: 'hidden' }}>
          <LayoutContainer
            viewports={viewports}
            layout={layout}
            activeId={activeId}
            onActivate={handleActivate}
            showHeaders={showHeaders}
            theme={theme}
            gap={gap}
          />
        </div>
      </div>
    </ViewportSyncProvider>
  );
}

export default MultiViewport;
