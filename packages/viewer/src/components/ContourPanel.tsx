/**
 * ContourPanel component - Controls for contour visualization
 */

import React, { useState, useCallback } from 'react';
import type { ContourVariable, ColorMapType } from '../types';

export interface ContourPanelProps {
  /** Available variables */
  availableVariables: ContourVariable[];
  /** Currently selected variable */
  selectedVariable?: ContourVariable;
  /** On variable change */
  onVariableChange?: (variable: ContourVariable) => void;
  /** Current color map */
  colorMap: ColorMapType;
  /** On color map change */
  onColorMapChange?: (colorMap: ColorMapType) => void;
  /** Current range */
  range: { min: number; max: number };
  /** Auto range enabled */
  autoRange: boolean;
  /** On range change */
  onRangeChange?: (range: { min: number; max: number }) => void;
  /** On auto range toggle */
  onAutoRangeChange?: (auto: boolean) => void;
  /** Number of discrete levels (0 = continuous) */
  levels: number;
  /** On levels change */
  onLevelsChange?: (levels: number) => void;
  /** Theme */
  theme?: 'light' | 'dark';
  /** Collapsed state */
  collapsed?: boolean;
  /** On collapse toggle */
  onCollapseToggle?: () => void;
}

// Variable display names
const VARIABLE_LABELS: Record<ContourVariable, string> = {
  displacement_x: 'Displacement X',
  displacement_y: 'Displacement Y',
  displacement_z: 'Displacement Z',
  displacement_mag: 'Displacement Magnitude',
  velocity_x: 'Velocity X',
  velocity_y: 'Velocity Y',
  velocity_z: 'Velocity Z',
  velocity_mag: 'Velocity Magnitude',
  acceleration_x: 'Acceleration X',
  acceleration_y: 'Acceleration Y',
  acceleration_z: 'Acceleration Z',
  acceleration_mag: 'Acceleration Magnitude',
  stress_xx: 'Stress XX',
  stress_yy: 'Stress YY',
  stress_zz: 'Stress ZZ',
  stress_xy: 'Stress XY',
  stress_yz: 'Stress YZ',
  stress_zx: 'Stress ZX',
  von_mises_stress: 'von Mises Stress',
  principal_stress_1: 'Principal Stress 1',
  principal_stress_2: 'Principal Stress 2',
  principal_stress_3: 'Principal Stress 3',
  plastic_strain: 'Plastic Strain',
  effective_strain: 'Effective Strain',
};

// Variable groups
const VARIABLE_GROUPS = {
  Displacement: [
    'displacement_x',
    'displacement_y',
    'displacement_z',
    'displacement_mag',
  ] as ContourVariable[],
  Velocity: [
    'velocity_x',
    'velocity_y',
    'velocity_z',
    'velocity_mag',
  ] as ContourVariable[],
  Acceleration: [
    'acceleration_x',
    'acceleration_y',
    'acceleration_z',
    'acceleration_mag',
  ] as ContourVariable[],
  Stress: [
    'stress_xx',
    'stress_yy',
    'stress_zz',
    'stress_xy',
    'stress_yz',
    'stress_zx',
    'von_mises_stress',
    'principal_stress_1',
    'principal_stress_2',
    'principal_stress_3',
  ] as ContourVariable[],
  Strain: ['plastic_strain', 'effective_strain'] as ContourVariable[],
};

// Color map options
const COLOR_MAPS: { value: ColorMapType; label: string }[] = [
  { value: 'jet', label: 'Jet' },
  { value: 'viridis', label: 'Viridis' },
  { value: 'plasma', label: 'Plasma' },
  { value: 'rainbow', label: 'Rainbow' },
  { value: 'coolwarm', label: 'Cool-Warm' },
  { value: 'grayscale', label: 'Grayscale' },
];

/**
 * ContourPanel - UI for controlling contour visualization settings
 */
export function ContourPanel({
  availableVariables,
  selectedVariable,
  onVariableChange,
  colorMap,
  onColorMapChange,
  range,
  autoRange,
  onRangeChange,
  onAutoRangeChange,
  levels,
  onLevelsChange,
  theme = 'dark',
  collapsed = false,
  onCollapseToggle,
}: ContourPanelProps) {
  const [localMin, setLocalMin] = useState(range.min.toString());
  const [localMax, setLocalMax] = useState(range.max.toString());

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
    content: {
      padding: collapsed ? '0' : '16px',
      maxHeight: collapsed ? '0' : '500px',
      overflow: 'hidden',
      transition: 'all 0.2s ease-out',
    } as React.CSSProperties,
    section: {
      marginBottom: '16px',
    },
    label: {
      display: 'block',
      marginBottom: '6px',
      fontWeight: 500,
      color: isDark ? '#aaa' : '#666',
      fontSize: '12px',
      textTransform: 'uppercase' as const,
      letterSpacing: '0.5px',
    },
    select: {
      width: '100%',
      padding: '8px 12px',
      backgroundColor: isDark ? '#1a1a1a' : '#fff',
      color: isDark ? '#e0e0e0' : '#333',
      border: `1px solid ${isDark ? '#444' : '#ddd'}`,
      borderRadius: '4px',
      fontSize: '13px',
      cursor: 'pointer',
      outline: 'none',
    } as React.CSSProperties,
    optgroup: {
      fontWeight: 600,
      color: isDark ? '#888' : '#666',
    },
    rangeRow: {
      display: 'flex',
      gap: '8px',
      alignItems: 'center',
    },
    input: {
      flex: 1,
      padding: '8px 10px',
      backgroundColor: isDark ? '#1a1a1a' : '#fff',
      color: isDark ? '#e0e0e0' : '#333',
      border: `1px solid ${isDark ? '#444' : '#ddd'}`,
      borderRadius: '4px',
      fontSize: '13px',
      outline: 'none',
      width: '100%',
    } as React.CSSProperties,
    checkbox: {
      display: 'flex',
      alignItems: 'center',
      gap: '8px',
      cursor: 'pointer',
      marginTop: '8px',
    },
    slider: {
      width: '100%',
      height: '4px',
      borderRadius: '2px',
      appearance: 'none' as const,
      backgroundColor: isDark ? '#444' : '#ddd',
      outline: 'none',
      cursor: 'pointer',
    },
    colorMapPreview: {
      display: 'flex',
      gap: '4px',
      marginTop: '8px',
    },
    colorMapSwatch: {
      height: '16px',
      flex: 1,
      borderRadius: '2px',
    },
  };

  const handleMinChange = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    setLocalMin(e.target.value);
  }, []);

  const handleMaxChange = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    setLocalMax(e.target.value);
  }, []);

  const handleRangeBlur = useCallback(() => {
    const min = parseFloat(localMin);
    const max = parseFloat(localMax);
    if (!isNaN(min) && !isNaN(max) && min < max) {
      onRangeChange?.({ min, max });
    }
  }, [localMin, localMax, onRangeChange]);

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === 'Enter') {
        handleRangeBlur();
      }
    },
    [handleRangeBlur]
  );

  // Update local state when range prop changes
  React.useEffect(() => {
    setLocalMin(range.min.toExponential(3));
    setLocalMax(range.max.toExponential(3));
  }, [range.min, range.max]);

  // Filter available variables
  const filterVariables = (vars: ContourVariable[]) =>
    vars.filter((v) => availableVariables.includes(v));

  // Generate color map preview gradient
  const getColorMapGradient = (map: ColorMapType): string => {
    const gradients: Record<ColorMapType, string> = {
      jet: 'linear-gradient(to right, #00008B, #0000FF, #00FFFF, #00FF00, #FFFF00, #FF0000, #8B0000)',
      viridis: 'linear-gradient(to right, #440154, #482878, #3E4A89, #31688E, #26828E, #1F9E89, #35B779, #6DCD59, #B4DE2C, #FDE725)',
      plasma: 'linear-gradient(to right, #0D0887, #5B02A3, #9A179B, #CB4678, #EB7852, #FBB32F, #F0F921)',
      rainbow: 'linear-gradient(to right, #FF0000, #FF7F00, #FFFF00, #00FF00, #0000FF, #4B0082, #8B00FF)',
      coolwarm: 'linear-gradient(to right, #3B4CC0, #6788EE, #9ABBFF, #C9D8EF, #F7F7F7, #F6CEC8, #F09D9D, #D6604D, #B40426)',
      grayscale: 'linear-gradient(to right, #000000, #FFFFFF)',
    };
    return gradients[map];
  };

  return (
    <div style={styles.container}>
      <div style={styles.header} onClick={onCollapseToggle}>
        <span style={styles.headerTitle}>Contour Settings</span>
        <span>{collapsed ? '▼' : '▲'}</span>
      </div>

      <div style={styles.content}>
        {/* Variable Selection */}
        <div style={styles.section}>
          <label style={styles.label}>Variable</label>
          <select
            style={styles.select}
            value={selectedVariable || ''}
            onChange={(e) =>
              onVariableChange?.(e.target.value as ContourVariable)
            }
          >
            <option value="">None</option>
            {Object.entries(VARIABLE_GROUPS).map(([group, vars]) => {
              const filtered = filterVariables(vars);
              if (filtered.length === 0) return null;
              return (
                <optgroup key={group} label={group} style={styles.optgroup}>
                  {filtered.map((v) => (
                    <option key={v} value={v}>
                      {VARIABLE_LABELS[v]}
                    </option>
                  ))}
                </optgroup>
              );
            })}
          </select>
        </div>

        {/* Color Map */}
        <div style={styles.section}>
          <label style={styles.label}>Color Map</label>
          <select
            style={styles.select}
            value={colorMap}
            onChange={(e) =>
              onColorMapChange?.(e.target.value as ColorMapType)
            }
          >
            {COLOR_MAPS.map((cm) => (
              <option key={cm.value} value={cm.value}>
                {cm.label}
              </option>
            ))}
          </select>
          <div
            style={{
              ...styles.colorMapPreview,
              background: getColorMapGradient(colorMap),
              height: '16px',
              marginTop: '8px',
              borderRadius: '4px',
            }}
          />
        </div>

        {/* Range */}
        <div style={styles.section}>
          <label style={styles.label}>Range</label>
          <div style={styles.rangeRow}>
            <input
              type="text"
              style={styles.input}
              value={localMin}
              onChange={handleMinChange}
              onBlur={handleRangeBlur}
              onKeyDown={handleKeyDown}
              disabled={autoRange}
              placeholder="Min"
            />
            <span>-</span>
            <input
              type="text"
              style={styles.input}
              value={localMax}
              onChange={handleMaxChange}
              onBlur={handleRangeBlur}
              onKeyDown={handleKeyDown}
              disabled={autoRange}
              placeholder="Max"
            />
          </div>
          <label style={styles.checkbox}>
            <input
              type="checkbox"
              checked={autoRange}
              onChange={(e) => onAutoRangeChange?.(e.target.checked)}
            />
            <span>Auto range</span>
          </label>
        </div>

        {/* Discrete Levels */}
        <div style={styles.section}>
          <label style={styles.label}>
            Levels: {levels === 0 ? 'Continuous' : levels}
          </label>
          <input
            type="range"
            style={styles.slider}
            min="0"
            max="20"
            value={levels}
            onChange={(e) => onLevelsChange?.(parseInt(e.target.value))}
          />
        </div>
      </div>
    </div>
  );
}

export default ContourPanel;
