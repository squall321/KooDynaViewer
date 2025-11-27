/**
 * PartTree component - Hierarchical part list with visibility controls
 */

import React, { useState, useCallback, useMemo } from 'react';
import type { PartInfo } from '../types';

export interface PartTreeProps {
  /** List of parts */
  parts: PartInfo[];
  /** Currently selected part IDs */
  selectedParts?: number[];
  /** On part selection change */
  onSelectionChange?: (partIds: number[]) => void;
  /** On visibility change */
  onVisibilityChange?: (partId: number, visible: boolean) => void;
  /** Show all parts */
  onShowAll?: () => void;
  /** Hide all parts */
  onHideAll?: () => void;
  /** Invert visibility */
  onInvertVisibility?: () => void;
  /** On part focus (zoom to part) */
  onFocus?: (partId: number) => void;
  /** Theme */
  theme?: 'light' | 'dark';
  /** Width */
  width?: number | string;
  /** Height */
  height?: number | string;
}

interface PartItemProps {
  part: PartInfo;
  selected: boolean;
  onSelect: (partId: number, multi: boolean) => void;
  onToggleVisibility: (partId: number) => void;
  onFocus?: (partId: number) => void;
  isDark: boolean;
}

/**
 * Individual part item in the tree
 */
function PartItem({
  part,
  selected,
  onSelect,
  onToggleVisibility,
  onFocus,
  isDark,
}: PartItemProps) {
  const styles = {
    item: {
      display: 'flex',
      alignItems: 'center',
      padding: '6px 12px',
      cursor: 'pointer',
      backgroundColor: selected
        ? isDark
          ? '#3d5a80'
          : '#e3f2fd'
        : 'transparent',
      borderBottom: `1px solid ${isDark ? '#333' : '#eee'}`,
      transition: 'background-color 0.15s',
    } as React.CSSProperties,
    visibilityBtn: {
      width: '24px',
      height: '24px',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      cursor: 'pointer',
      borderRadius: '4px',
      backgroundColor: 'transparent',
      border: 'none',
      color: part.visible
        ? isDark
          ? '#4fc3f7'
          : '#1976d2'
        : isDark
        ? '#666'
        : '#ccc',
      fontSize: '14px',
      marginRight: '8px',
      flexShrink: 0,
    } as React.CSSProperties,
    partInfo: {
      flex: 1,
      overflow: 'hidden',
    },
    partName: {
      fontSize: '13px',
      fontWeight: 500,
      color: isDark ? '#e0e0e0' : '#333',
      whiteSpace: 'nowrap' as const,
      overflow: 'hidden',
      textOverflow: 'ellipsis',
    },
    partDetails: {
      fontSize: '11px',
      color: isDark ? '#888' : '#999',
      marginTop: '2px',
    },
    focusBtn: {
      width: '24px',
      height: '24px',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      cursor: 'pointer',
      borderRadius: '4px',
      backgroundColor: 'transparent',
      border: 'none',
      color: isDark ? '#888' : '#999',
      fontSize: '12px',
      marginLeft: '4px',
      opacity: 0,
      transition: 'opacity 0.15s',
    } as React.CSSProperties,
  };

  const handleClick = useCallback(
    (e: React.MouseEvent) => {
      onSelect(part.id, e.ctrlKey || e.metaKey);
    },
    [part.id, onSelect]
  );

  const handleVisibilityClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onToggleVisibility(part.id);
    },
    [part.id, onToggleVisibility]
  );

  const handleFocusClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onFocus?.(part.id);
    },
    [part.id, onFocus]
  );

  const handleDoubleClick = useCallback(() => {
    onFocus?.(part.id);
  }, [part.id, onFocus]);

  return (
    <div
      style={styles.item}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
      className="part-tree-item"
    >
      <button
        style={styles.visibilityBtn}
        onClick={handleVisibilityClick}
        title={part.visible ? 'Hide part' : 'Show part'}
      >
        {part.visible ? '👁' : '👁‍🗨'}
      </button>
      <div style={styles.partInfo}>
        <div style={styles.partName}>
          {part.name || `Part ${part.id}`}
        </div>
        <div style={styles.partDetails}>
          ID: {part.id} | Elements: {part.elementCount.toLocaleString()}
        </div>
      </div>
      {onFocus && (
        <button
          style={styles.focusBtn}
          onClick={handleFocusClick}
          title="Focus on part"
          className="part-tree-focus-btn"
        >
          🎯
        </button>
      )}
    </div>
  );
}

/**
 * PartTree - Hierarchical list of parts with visibility and selection controls
 */
export function PartTree({
  parts,
  selectedParts = [],
  onSelectionChange,
  onVisibilityChange,
  onShowAll,
  onHideAll,
  onInvertVisibility,
  onFocus,
  theme = 'dark',
  width = 280,
  height = '100%',
}: PartTreeProps) {
  const [searchQuery, setSearchQuery] = useState('');
  const [collapsed, setCollapsed] = useState(false);

  const isDark = theme === 'dark';

  const styles = {
    container: {
      width: typeof width === 'number' ? `${width}px` : width,
      height: typeof height === 'number' ? `${height}px` : height,
      backgroundColor: isDark ? '#2d2d2d' : '#ffffff',
      color: isDark ? '#e0e0e0' : '#333333',
      borderRadius: '8px',
      boxShadow: isDark
        ? '0 4px 12px rgba(0, 0, 0, 0.4)'
        : '0 4px 12px rgba(0, 0, 0, 0.1)',
      display: 'flex',
      flexDirection: 'column' as const,
      overflow: 'hidden',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
    },
    header: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      padding: '12px 16px',
      backgroundColor: isDark ? '#383838' : '#f5f5f5',
      borderBottom: `1px solid ${isDark ? '#444' : '#ddd'}`,
      cursor: 'pointer',
      userSelect: 'none' as const,
    },
    headerTitle: {
      fontWeight: 600,
      fontSize: '14px',
    },
    headerStats: {
      fontSize: '12px',
      color: isDark ? '#888' : '#999',
    },
    toolbar: {
      display: 'flex',
      gap: '4px',
      padding: '8px 12px',
      borderBottom: `1px solid ${isDark ? '#333' : '#eee'}`,
    },
    toolbarBtn: {
      padding: '4px 8px',
      backgroundColor: isDark ? '#444' : '#f0f0f0',
      border: 'none',
      borderRadius: '4px',
      color: isDark ? '#e0e0e0' : '#333',
      fontSize: '11px',
      cursor: 'pointer',
      transition: 'background-color 0.15s',
    } as React.CSSProperties,
    searchContainer: {
      padding: '8px 12px',
      borderBottom: `1px solid ${isDark ? '#333' : '#eee'}`,
    },
    searchInput: {
      width: '100%',
      padding: '8px 12px',
      backgroundColor: isDark ? '#1a1a1a' : '#fff',
      color: isDark ? '#e0e0e0' : '#333',
      border: `1px solid ${isDark ? '#444' : '#ddd'}`,
      borderRadius: '4px',
      fontSize: '13px',
      outline: 'none',
    } as React.CSSProperties,
    list: {
      flex: 1,
      overflowY: 'auto' as const,
      overflowX: 'hidden' as const,
    },
    emptyState: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      height: '100px',
      color: isDark ? '#666' : '#999',
      fontSize: '13px',
    },
    summary: {
      padding: '8px 12px',
      borderTop: `1px solid ${isDark ? '#333' : '#eee'}`,
      fontSize: '11px',
      color: isDark ? '#888' : '#999',
      backgroundColor: isDark ? '#252525' : '#fafafa',
    },
  };

  // Filter parts by search query
  const filteredParts = useMemo(() => {
    if (!searchQuery.trim()) return parts;
    const query = searchQuery.toLowerCase();
    return parts.filter(
      (p) =>
        (p.name && p.name.toLowerCase().includes(query)) ||
        p.id.toString().includes(query)
    );
  }, [parts, searchQuery]);

  // Handle part selection
  const handleSelect = useCallback(
    (partId: number, multi: boolean) => {
      if (!onSelectionChange) return;

      if (multi) {
        // Toggle selection
        if (selectedParts.includes(partId)) {
          onSelectionChange(selectedParts.filter((id) => id !== partId));
        } else {
          onSelectionChange([...selectedParts, partId]);
        }
      } else {
        // Single selection
        onSelectionChange([partId]);
      }
    },
    [selectedParts, onSelectionChange]
  );

  // Handle visibility toggle
  const handleToggleVisibility = useCallback(
    (partId: number) => {
      const part = parts.find((p) => p.id === partId);
      if (part && onVisibilityChange) {
        onVisibilityChange(partId, !part.visible);
      }
    },
    [parts, onVisibilityChange]
  );

  // Statistics
  const visibleCount = parts.filter((p) => p.visible).length;
  const selectedCount = selectedParts.length;

  return (
    <div style={styles.container}>
      {/* Header */}
      <div
        style={styles.header}
        onClick={() => setCollapsed(!collapsed)}
      >
        <div>
          <span style={styles.headerTitle}>Parts</span>
          <span style={{ ...styles.headerStats, marginLeft: '8px' }}>
            ({parts.length})
          </span>
        </div>
        <span>{collapsed ? '▼' : '▲'}</span>
      </div>

      {!collapsed && (
        <>
          {/* Toolbar */}
          <div style={styles.toolbar}>
            <button
              style={styles.toolbarBtn}
              onClick={onShowAll}
              title="Show all parts"
            >
              Show All
            </button>
            <button
              style={styles.toolbarBtn}
              onClick={onHideAll}
              title="Hide all parts"
            >
              Hide All
            </button>
            <button
              style={styles.toolbarBtn}
              onClick={onInvertVisibility}
              title="Invert visibility"
            >
              Invert
            </button>
          </div>

          {/* Search */}
          <div style={styles.searchContainer}>
            <input
              type="text"
              style={styles.searchInput}
              placeholder="Search parts..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
          </div>

          {/* Part List */}
          <div style={styles.list}>
            {filteredParts.length === 0 ? (
              <div style={styles.emptyState}>
                {searchQuery ? 'No parts found' : 'No parts loaded'}
              </div>
            ) : (
              filteredParts.map((part) => (
                <PartItem
                  key={part.id}
                  part={part}
                  selected={selectedParts.includes(part.id)}
                  onSelect={handleSelect}
                  onToggleVisibility={handleToggleVisibility}
                  onFocus={onFocus}
                  isDark={isDark}
                />
              ))
            )}
          </div>

          {/* Summary */}
          <div style={styles.summary}>
            {visibleCount} of {parts.length} visible
            {selectedCount > 0 && ` | ${selectedCount} selected`}
          </div>
        </>
      )}

      {/* CSS for hover effects */}
      <style>{`
        .part-tree-item:hover {
          background-color: ${isDark ? '#353535' : '#f5f5f5'} !important;
        }
        .part-tree-item:hover .part-tree-focus-btn {
          opacity: 1 !important;
        }
      `}</style>
    </div>
  );
}

export default PartTree;
