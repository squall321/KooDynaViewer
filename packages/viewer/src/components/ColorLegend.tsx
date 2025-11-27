/**
 * ColorLegend component - Displays color scale for contour visualization
 */

import React, { useMemo } from 'react';
import type { ColorMapType } from '../types';

export interface ColorLegendProps {
  /** Variable name */
  variable?: string;
  /** Unit (optional) */
  unit?: string;
  /** Minimum value */
  min: number;
  /** Maximum value */
  max: number;
  /** Color map type */
  colorMap: ColorMapType;
  /** Number of tick marks (default: 5) */
  ticks?: number;
  /** Orientation */
  orientation?: 'vertical' | 'horizontal';
  /** Width (for vertical) or height (for horizontal) */
  size?: number;
  /** Theme */
  theme?: 'light' | 'dark';
  /** Show as discrete levels */
  discreteLevels?: number;
}

// Color map gradients
const COLOR_MAP_GRADIENTS: Record<ColorMapType, string[]> = {
  jet: ['#00008B', '#0000FF', '#00FFFF', '#00FF00', '#FFFF00', '#FF0000', '#8B0000'],
  viridis: ['#440154', '#482878', '#3E4A89', '#31688E', '#26828E', '#1F9E89', '#35B779', '#6DCD59', '#B4DE2C', '#FDE725'],
  plasma: ['#0D0887', '#5B02A3', '#9A179B', '#CB4678', '#EB7852', '#FBB32F', '#F0F921'],
  rainbow: ['#FF0000', '#FF7F00', '#FFFF00', '#00FF00', '#0000FF', '#4B0082', '#8B00FF'],
  coolwarm: ['#3B4CC0', '#6788EE', '#9ABBFF', '#C9D8EF', '#F7F7F7', '#F6CEC8', '#F09D9D', '#D6604D', '#B40426'],
  grayscale: ['#000000', '#FFFFFF'],
};

/**
 * Format number for display
 */
function formatNumber(value: number): string {
  const abs = Math.abs(value);
  if (abs === 0) return '0';
  if (abs >= 1e6) return value.toExponential(2);
  if (abs >= 1000) return value.toFixed(0);
  if (abs >= 1) return value.toFixed(2);
  if (abs >= 0.01) return value.toFixed(4);
  return value.toExponential(2);
}

/**
 * Get color at a normalized position (0-1) in the color map
 */
function getColorAt(colorMap: ColorMapType, t: number): string {
  const colors = COLOR_MAP_GRADIENTS[colorMap];
  const n = colors.length - 1;
  const index = t * n;
  const i = Math.floor(index);

  if (i >= n) return colors[n];
  if (i < 0) return colors[0];

  // Interpolate between colors
  const frac = index - i;
  const c1 = hexToRgb(colors[i]);
  const c2 = hexToRgb(colors[i + 1]);

  const r = Math.round(c1.r + (c2.r - c1.r) * frac);
  const g = Math.round(c1.g + (c2.g - c1.g) * frac);
  const b = Math.round(c1.b + (c2.b - c1.b) * frac);

  return `rgb(${r}, ${g}, ${b})`;
}

function hexToRgb(hex: string): { r: number; g: number; b: number } {
  const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
  return result
    ? {
        r: parseInt(result[1], 16),
        g: parseInt(result[2], 16),
        b: parseInt(result[3], 16),
      }
    : { r: 0, g: 0, b: 0 };
}

/**
 * ColorLegend - Displays the color scale for contour visualization
 */
export function ColorLegend({
  variable,
  unit,
  min,
  max,
  colorMap,
  ticks = 5,
  orientation = 'vertical',
  size = 200,
  theme = 'dark',
  discreteLevels = 0,
}: ColorLegendProps) {
  const isDark = theme === 'dark';
  const isVertical = orientation === 'vertical';

  const styles = {
    container: {
      display: 'flex',
      flexDirection: isVertical ? ('row' as const) : ('column' as const),
      backgroundColor: isDark ? '#2d2d2dcc' : '#ffffffcc',
      backdropFilter: 'blur(8px)',
      borderRadius: '8px',
      padding: '12px',
      boxShadow: isDark
        ? '0 4px 12px rgba(0, 0, 0, 0.4)'
        : '0 4px 12px rgba(0, 0, 0, 0.1)',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      fontSize: '11px',
      color: isDark ? '#e0e0e0' : '#333333',
    },
    header: {
      marginBottom: '8px',
      textAlign: 'center' as const,
    },
    variable: {
      fontWeight: 600,
      fontSize: '12px',
      marginBottom: '2px',
    },
    unit: {
      color: isDark ? '#888' : '#666',
      fontSize: '10px',
    },
    colorBar: {
      [isVertical ? 'width' : 'height']: '20px',
      [isVertical ? 'height' : 'width']: `${size}px`,
      borderRadius: '4px',
      overflow: 'hidden',
      display: 'flex',
      flexDirection: isVertical ? ('column' as const) : ('row' as const),
    },
    tickContainer: {
      display: 'flex',
      flexDirection: isVertical ? ('column' as const) : ('row' as const),
      justifyContent: 'space-between',
      [isVertical ? 'marginLeft' : 'marginTop']: '8px',
      [isVertical ? 'height' : 'width']: `${size}px`,
    },
    tick: {
      display: 'flex',
      alignItems: 'center',
      fontSize: '10px',
      color: isDark ? '#aaa' : '#666',
      whiteSpace: 'nowrap' as const,
    },
  };

  // Generate tick values
  const tickValues = useMemo(() => {
    const values: number[] = [];
    for (let i = 0; i < ticks; i++) {
      const t = i / (ticks - 1);
      values.push(min + (max - min) * t);
    }
    return isVertical ? values.reverse() : values;
  }, [min, max, ticks, isVertical]);

  // Generate gradient or discrete colors
  const gradient = useMemo(() => {
    if (discreteLevels > 0) {
      // Discrete levels
      const levels: string[] = [];
      for (let i = 0; i < discreteLevels; i++) {
        const t = (i + 0.5) / discreteLevels;
        levels.push(getColorAt(colorMap, t));
      }
      return levels;
    } else {
      // Continuous gradient
      const colors = COLOR_MAP_GRADIENTS[colorMap];
      const stops = colors.map((color, i) => {
        const percent = (i / (colors.length - 1)) * 100;
        return `${color} ${percent}%`;
      });
      const direction = isVertical ? 'to top' : 'to right';
      return `linear-gradient(${direction}, ${stops.join(', ')})`;
    }
  }, [colorMap, discreteLevels, isVertical]);

  return (
    <div style={styles.container}>
      {/* Color bar */}
      <div style={styles.colorBar}>
        {discreteLevels > 0 ? (
          // Discrete levels
          (gradient as string[]).map((color, i) => (
            <div
              key={i}
              style={{
                flex: 1,
                backgroundColor: color,
              }}
            />
          ))
        ) : (
          // Continuous gradient
          <div
            style={{
              flex: 1,
              background: gradient as string,
            }}
          />
        )}
      </div>

      {/* Ticks and labels */}
      <div style={styles.tickContainer}>
        {tickValues.map((value, i) => (
          <div key={i} style={styles.tick}>
            {formatNumber(value)}
          </div>
        ))}
      </div>

      {/* Variable name and unit (for horizontal) */}
      {!isVertical && variable && (
        <div style={{ ...styles.header, marginTop: '8px', marginBottom: 0 }}>
          <div style={styles.variable}>{variable}</div>
          {unit && <div style={styles.unit}>[{unit}]</div>}
        </div>
      )}
    </div>
  );
}

/**
 * Compact horizontal color legend
 */
export function CompactColorLegend({
  variable,
  unit,
  min,
  max,
  colorMap,
  theme = 'dark',
}: Omit<ColorLegendProps, 'orientation' | 'size' | 'ticks' | 'discreteLevels'>) {
  const isDark = theme === 'dark';

  const colors = COLOR_MAP_GRADIENTS[colorMap];
  const gradient = colors.map((color, i) => {
    const percent = (i / (colors.length - 1)) * 100;
    return `${color} ${percent}%`;
  });

  const styles = {
    container: {
      display: 'flex',
      flexDirection: 'column' as const,
      backgroundColor: isDark ? '#2d2d2dcc' : '#ffffffcc',
      backdropFilter: 'blur(8px)',
      borderRadius: '6px',
      padding: '8px 12px',
      boxShadow: isDark
        ? '0 2px 8px rgba(0, 0, 0, 0.3)'
        : '0 2px 8px rgba(0, 0, 0, 0.1)',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      fontSize: '10px',
      color: isDark ? '#e0e0e0' : '#333333',
      minWidth: '160px',
    },
    header: {
      display: 'flex',
      justifyContent: 'space-between',
      alignItems: 'center',
      marginBottom: '4px',
    },
    variable: {
      fontWeight: 600,
      fontSize: '11px',
    },
    unit: {
      color: isDark ? '#888' : '#666',
      fontSize: '10px',
    },
    colorBar: {
      height: '8px',
      borderRadius: '4px',
      background: `linear-gradient(to right, ${gradient.join(', ')})`,
      marginBottom: '2px',
    },
    values: {
      display: 'flex',
      justifyContent: 'space-between',
      color: isDark ? '#aaa' : '#666',
    },
  };

  return (
    <div style={styles.container}>
      <div style={styles.header}>
        <span style={styles.variable}>{variable || 'Value'}</span>
        {unit && <span style={styles.unit}>[{unit}]</span>}
      </div>
      <div style={styles.colorBar} />
      <div style={styles.values}>
        <span>{formatNumber(min)}</span>
        <span>{formatNumber(max)}</span>
      </div>
    </div>
  );
}

export default ColorLegend;
