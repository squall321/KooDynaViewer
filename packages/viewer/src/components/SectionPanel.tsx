/**
 * SectionPanel component - Section cutting plane controls
 */

import React, { useCallback } from 'react';
import type { SectionPlane } from '../types';

export interface SectionPanelProps {
  /** Section planes */
  planes: SectionPlane[];
  /** On plane change */
  onPlaneChange?: (index: number, plane: SectionPlane) => void;
  /** On add plane */
  onAddPlane?: () => void;
  /** On remove plane */
  onRemovePlane?: (index: number) => void;
  /** Bounding box for slider limits */
  boundingBox?: {
    min: [number, number, number];
    max: [number, number, number];
  };
  /** Theme */
  theme?: 'light' | 'dark';
  /** Collapsed state */
  collapsed?: boolean;
  /** On collapse toggle */
  onCollapseToggle?: () => void;
}

interface PlaneControlProps {
  plane: SectionPlane;
  index: number;
  onChange: (index: number, plane: SectionPlane) => void;
  onRemove: (index: number) => void;
  boundingBox?: {
    min: [number, number, number];
    max: [number, number, number];
  };
  isDark: boolean;
}

const AXIS_NORMALS: Record<string, [number, number, number]> = {
  X: [1, 0, 0],
  Y: [0, 1, 0],
  Z: [0, 0, 1],
};

/**
 * Get axis name from normal vector
 */
function getAxisFromNormal(normal: [number, number, number]): string | null {
  if (Math.abs(normal[0]) > 0.99) return 'X';
  if (Math.abs(normal[1]) > 0.99) return 'Y';
  if (Math.abs(normal[2]) > 0.99) return 'Z';
  return null;
}

/**
 * Individual plane control
 */
function PlaneControl({
  plane,
  index,
  onChange,
  onRemove,
  boundingBox,
  isDark,
}: PlaneControlProps) {
  const axis = getAxisFromNormal(plane.normal);
  const axisIndex = axis === 'X' ? 0 : axis === 'Y' ? 1 : 2;

  const styles = {
    plane: {
      backgroundColor: isDark ? '#383838' : '#f5f5f5',
      borderRadius: '6px',
      padding: '12px',
      marginBottom: '8px',
    },
    header: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      marginBottom: '12px',
    },
    title: {
      fontWeight: 600,
      fontSize: '13px',
      color: isDark ? '#e0e0e0' : '#333',
    },
    headerControls: {
      display: 'flex',
      gap: '4px',
      alignItems: 'center',
    },
    enableBtn: {
      padding: '4px 8px',
      backgroundColor: plane.enabled
        ? '#4a9eff'
        : isDark
        ? '#555'
        : '#ddd',
      border: 'none',
      borderRadius: '4px',
      color: plane.enabled ? '#fff' : isDark ? '#aaa' : '#666',
      fontSize: '11px',
      cursor: 'pointer',
    } as React.CSSProperties,
    removeBtn: {
      width: '24px',
      height: '24px',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      backgroundColor: 'transparent',
      border: 'none',
      borderRadius: '4px',
      color: isDark ? '#888' : '#999',
      fontSize: '14px',
      cursor: 'pointer',
    } as React.CSSProperties,
    row: {
      display: 'flex',
      gap: '8px',
      alignItems: 'center',
      marginBottom: '8px',
    },
    label: {
      fontSize: '12px',
      color: isDark ? '#aaa' : '#666',
      width: '50px',
      flexShrink: 0,
    },
    axisButtons: {
      display: 'flex',
      gap: '4px',
    },
    axisBtn: (active: boolean) => ({
      padding: '4px 12px',
      backgroundColor: active
        ? '#4a9eff'
        : isDark
        ? '#444'
        : '#e0e0e0',
      border: 'none',
      borderRadius: '4px',
      color: active ? '#fff' : isDark ? '#e0e0e0' : '#333',
      fontSize: '12px',
      fontWeight: active ? 600 : 400,
      cursor: 'pointer',
    }) as React.CSSProperties,
    slider: {
      flex: 1,
      height: '4px',
      borderRadius: '2px',
      appearance: 'none' as const,
      backgroundColor: isDark ? '#555' : '#ddd',
      outline: 'none',
      cursor: 'pointer',
    },
    valueInput: {
      width: '70px',
      padding: '4px 8px',
      backgroundColor: isDark ? '#1a1a1a' : '#fff',
      color: isDark ? '#e0e0e0' : '#333',
      border: `1px solid ${isDark ? '#444' : '#ddd'}`,
      borderRadius: '4px',
      fontSize: '12px',
      textAlign: 'right' as const,
    } as React.CSSProperties,
    flipBtn: {
      padding: '4px 8px',
      backgroundColor: isDark ? '#444' : '#e0e0e0',
      border: 'none',
      borderRadius: '4px',
      color: isDark ? '#e0e0e0' : '#333',
      fontSize: '11px',
      cursor: 'pointer',
    } as React.CSSProperties,
  };

  const handleAxisChange = useCallback(
    (newAxis: string) => {
      const newNormal = AXIS_NORMALS[newAxis];
      // Calculate new position based on axis
      const newAxisIndex = newAxis === 'X' ? 0 : newAxis === 'Y' ? 1 : 2;
      const newOrigin: [number, number, number] = [
        plane.origin[0],
        plane.origin[1],
        plane.origin[2],
      ];
      // Keep position centered
      if (boundingBox) {
        newOrigin[newAxisIndex] =
          (boundingBox.min[newAxisIndex] + boundingBox.max[newAxisIndex]) / 2;
      }
      onChange(index, { ...plane, normal: newNormal, origin: newOrigin });
    },
    [index, plane, boundingBox, onChange]
  );

  const handlePositionChange = useCallback(
    (value: number) => {
      const newOrigin: [number, number, number] = [
        plane.origin[0],
        plane.origin[1],
        plane.origin[2],
      ];
      newOrigin[axisIndex] = value;
      onChange(index, { ...plane, origin: newOrigin });
    },
    [index, plane, axisIndex, onChange]
  );

  const handleFlip = useCallback(() => {
    const newNormal: [number, number, number] = [
      -plane.normal[0],
      -plane.normal[1],
      -plane.normal[2],
    ];
    onChange(index, { ...plane, normal: newNormal });
  }, [index, plane, onChange]);

  const handleToggleEnabled = useCallback(() => {
    onChange(index, { ...plane, enabled: !plane.enabled });
  }, [index, plane, onChange]);

  // Slider range
  const min = boundingBox?.min[axisIndex] ?? -100;
  const max = boundingBox?.max[axisIndex] ?? 100;
  const position = plane.origin[axisIndex];

  return (
    <div style={styles.plane}>
      <div style={styles.header}>
        <span style={styles.title}>Plane {index + 1}</span>
        <div style={styles.headerControls}>
          <button style={styles.enableBtn} onClick={handleToggleEnabled}>
            {plane.enabled ? 'ON' : 'OFF'}
          </button>
          <button
            style={styles.removeBtn}
            onClick={() => onRemove(index)}
            title="Remove plane"
          >
            ✕
          </button>
        </div>
      </div>

      {/* Axis Selection */}
      <div style={styles.row}>
        <span style={styles.label}>Axis</span>
        <div style={styles.axisButtons}>
          {(['X', 'Y', 'Z'] as const).map((a) => (
            <button
              key={a}
              style={styles.axisBtn(axis === a)}
              onClick={() => handleAxisChange(a)}
            >
              {a}
            </button>
          ))}
        </div>
        <button style={styles.flipBtn} onClick={handleFlip} title="Flip direction">
          ⇄
        </button>
      </div>

      {/* Position Slider */}
      <div style={styles.row}>
        <span style={styles.label}>Position</span>
        <input
          type="range"
          style={styles.slider}
          min={min}
          max={max}
          step={(max - min) / 100}
          value={position}
          onChange={(e) => handlePositionChange(parseFloat(e.target.value))}
          disabled={!plane.enabled}
        />
        <input
          type="number"
          style={styles.valueInput}
          value={position.toFixed(2)}
          onChange={(e) => handlePositionChange(parseFloat(e.target.value))}
          disabled={!plane.enabled}
          step={(max - min) / 100}
        />
      </div>
    </div>
  );
}

/**
 * SectionPanel - Controls for section cutting planes
 */
export function SectionPanel({
  planes,
  onPlaneChange,
  onAddPlane,
  onRemovePlane,
  boundingBox,
  theme = 'dark',
  collapsed = false,
  onCollapseToggle,
}: SectionPanelProps) {
  const isDark = theme === 'dark';

  const styles = {
    container: {
      backgroundColor: isDark ? '#2d2d2d' : '#ffffff',
      color: isDark ? '#e0e0e0' : '#333333',
      borderRadius: '8px',
      boxShadow: isDark
        ? '0 4px 12px rgba(0, 0, 0, 0.4)'
        : '0 4px 12px rgba(0, 0, 0, 0.1)',
      width: '280px',
      overflow: 'hidden',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      fontSize: '13px',
    } as React.CSSProperties,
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
    headerCount: {
      fontSize: '12px',
      color: isDark ? '#888' : '#999',
      marginLeft: '8px',
    },
    content: {
      padding: collapsed ? '0' : '12px',
      maxHeight: collapsed ? '0' : '400px',
      overflow: collapsed ? 'hidden' : 'auto',
      transition: 'all 0.2s ease-out',
    } as React.CSSProperties,
    addButton: {
      width: '100%',
      padding: '10px',
      backgroundColor: isDark ? '#444' : '#f0f0f0',
      border: `2px dashed ${isDark ? '#555' : '#ccc'}`,
      borderRadius: '6px',
      color: isDark ? '#888' : '#666',
      fontSize: '13px',
      cursor: 'pointer',
      transition: 'background-color 0.15s',
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      gap: '8px',
    } as React.CSSProperties,
    emptyState: {
      textAlign: 'center' as const,
      padding: '20px',
      color: isDark ? '#666' : '#999',
      fontSize: '13px',
    },
  };

  const handlePlaneChange = useCallback(
    (index: number, plane: SectionPlane) => {
      onPlaneChange?.(index, plane);
    },
    [onPlaneChange]
  );

  const handleRemovePlane = useCallback(
    (index: number) => {
      onRemovePlane?.(index);
    },
    [onRemovePlane]
  );

  const enabledCount = planes.filter((p) => p.enabled).length;

  return (
    <div style={styles.container}>
      <div style={styles.header} onClick={onCollapseToggle}>
        <div>
          <span style={styles.headerTitle}>Section Planes</span>
          <span style={styles.headerCount}>
            ({enabledCount}/{planes.length})
          </span>
        </div>
        <span>{collapsed ? '▼' : '▲'}</span>
      </div>

      <div style={styles.content}>
        {planes.length === 0 ? (
          <div style={styles.emptyState}>
            No section planes defined.
            <br />
            Add a plane to cut through the model.
          </div>
        ) : (
          planes.map((plane, i) => (
            <PlaneControl
              key={i}
              plane={plane}
              index={i}
              onChange={handlePlaneChange}
              onRemove={handleRemovePlane}
              boundingBox={boundingBox}
              isDark={isDark}
            />
          ))
        )}

        <button
          style={styles.addButton}
          onClick={onAddPlane}
        >
          <span>+</span>
          <span>Add Section Plane</span>
        </button>
      </div>
    </div>
  );
}

export default SectionPanel;
