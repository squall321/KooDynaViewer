/**
 * Toolbar component - Main viewer controls
 */

import React, { useState, useCallback } from 'react';

export interface ToolbarProps {
  /** Current render mode */
  renderMode: 'solid' | 'wireframe' | 'solid+wireframe';
  /** On render mode change */
  onRenderModeChange?: (mode: 'solid' | 'wireframe' | 'solid+wireframe') => void;
  /** On view change */
  onViewChange?: (view: 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'isometric') => void;
  /** On fit all */
  onFitAll?: () => void;
  /** On screenshot */
  onScreenshot?: () => void;
  /** On export */
  onExport?: () => void;
  /** On settings */
  onSettings?: () => void;
  /** On fullscreen toggle */
  onFullscreen?: () => void;
  /** Is fullscreen */
  isFullscreen?: boolean;
  /** Theme */
  theme?: 'light' | 'dark';
  /** Position */
  position?: 'top' | 'bottom';
}

interface ToolbarButtonProps {
  icon: string;
  label: string;
  onClick?: () => void;
  active?: boolean;
  disabled?: boolean;
  isDark: boolean;
}

function ToolbarButton({
  icon,
  label,
  onClick,
  active = false,
  disabled = false,
  isDark,
}: ToolbarButtonProps) {
  const styles = {
    button: {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      width: '36px',
      height: '36px',
      backgroundColor: active
        ? '#4a9eff'
        : 'transparent',
      border: 'none',
      borderRadius: '6px',
      color: active
        ? '#fff'
        : disabled
        ? isDark
          ? '#555'
          : '#ccc'
        : isDark
        ? '#e0e0e0'
        : '#333',
      fontSize: '18px',
      cursor: disabled ? 'not-allowed' : 'pointer',
      opacity: disabled ? 0.5 : 1,
      transition: 'background-color 0.15s',
    } as React.CSSProperties,
  };

  return (
    <button
      style={styles.button}
      onClick={onClick}
      disabled={disabled}
      title={label}
      className="toolbar-btn"
    >
      {icon}
    </button>
  );
}

interface ToolbarDividerProps {
  isDark: boolean;
}

function ToolbarDivider({ isDark }: ToolbarDividerProps) {
  return (
    <div
      style={{
        width: '1px',
        height: '24px',
        backgroundColor: isDark ? '#444' : '#ddd',
        margin: '0 4px',
      }}
    />
  );
}

interface DropdownMenuProps {
  items: { icon: string; label: string; value: string }[];
  onSelect: (value: string) => void;
  isDark: boolean;
}

function DropdownMenu({ items, onSelect, isDark }: DropdownMenuProps) {
  const styles = {
    menu: {
      position: 'absolute' as const,
      top: '100%',
      left: '50%',
      transform: 'translateX(-50%)',
      backgroundColor: isDark ? '#383838' : '#fff',
      borderRadius: '8px',
      boxShadow: isDark
        ? '0 4px 12px rgba(0, 0, 0, 0.4)'
        : '0 4px 12px rgba(0, 0, 0, 0.15)',
      padding: '4px',
      marginTop: '4px',
      zIndex: 100,
      minWidth: '120px',
    },
    item: {
      display: 'flex',
      alignItems: 'center',
      gap: '8px',
      width: '100%',
      padding: '8px 12px',
      backgroundColor: 'transparent',
      border: 'none',
      borderRadius: '4px',
      color: isDark ? '#e0e0e0' : '#333',
      fontSize: '12px',
      cursor: 'pointer',
      textAlign: 'left' as const,
    } as React.CSSProperties,
  };

  return (
    <div style={styles.menu}>
      {items.map((item) => (
        <button
          key={item.value}
          style={styles.item}
          onClick={() => onSelect(item.value)}
          className="dropdown-item"
        >
          <span>{item.icon}</span>
          <span>{item.label}</span>
        </button>
      ))}
    </div>
  );
}

/**
 * Toolbar - Main viewer controls
 */
export function Toolbar({
  renderMode,
  onRenderModeChange,
  onViewChange,
  onFitAll,
  onScreenshot,
  onExport,
  onSettings,
  onFullscreen,
  isFullscreen = false,
  theme = 'dark',
  position = 'top',
}: ToolbarProps) {
  const [showViewMenu, setShowViewMenu] = useState(false);
  const [showExportMenu, setShowExportMenu] = useState(false);

  const isDark = theme === 'dark';

  const styles = {
    container: {
      display: 'flex',
      alignItems: 'center',
      gap: '4px',
      padding: '8px 12px',
      backgroundColor: isDark ? '#2d2d2dcc' : '#ffffffcc',
      backdropFilter: 'blur(8px)',
      borderRadius: position === 'top' ? '0 0 8px 8px' : '8px 8px 0 0',
      boxShadow: isDark
        ? '0 2px 8px rgba(0, 0, 0, 0.3)'
        : '0 2px 8px rgba(0, 0, 0, 0.1)',
      fontFamily:
        '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
    },
    dropdownContainer: {
      position: 'relative' as const,
    },
    spacer: {
      flex: 1,
    },
  };

  const viewItems = [
    { icon: '⬆️', label: 'Front', value: 'front' },
    { icon: '⬇️', label: 'Back', value: 'back' },
    { icon: '⬅️', label: 'Left', value: 'left' },
    { icon: '➡️', label: 'Right', value: 'right' },
    { icon: '🔼', label: 'Top', value: 'top' },
    { icon: '🔽', label: 'Bottom', value: 'bottom' },
    { icon: '🎲', label: 'Isometric', value: 'isometric' },
  ];

  const exportItems = [
    { icon: '📸', label: 'Screenshot', value: 'screenshot' },
    { icon: '📦', label: 'Export OBJ', value: 'obj' },
    { icon: '📐', label: 'Export STL', value: 'stl' },
    { icon: '📊', label: 'Export CSV', value: 'csv' },
  ];

  const handleViewSelect = useCallback(
    (value: string) => {
      onViewChange?.(value as 'front' | 'back' | 'left' | 'right' | 'top' | 'bottom' | 'isometric');
      setShowViewMenu(false);
    },
    [onViewChange]
  );

  const handleExportSelect = useCallback(
    (value: string) => {
      if (value === 'screenshot') {
        onScreenshot?.();
      } else {
        onExport?.();
      }
      setShowExportMenu(false);
    },
    [onScreenshot, onExport]
  );

  const cycleRenderMode = useCallback(() => {
    const modes: ('solid' | 'wireframe' | 'solid+wireframe')[] = [
      'solid',
      'wireframe',
      'solid+wireframe',
    ];
    const currentIndex = modes.indexOf(renderMode);
    const nextIndex = (currentIndex + 1) % modes.length;
    onRenderModeChange?.(modes[nextIndex]);
  }, [renderMode, onRenderModeChange]);

  const renderModeIcons: Record<string, string> = {
    solid: '🔲',
    wireframe: '📐',
    'solid+wireframe': '🔳',
  };

  return (
    <div style={styles.container}>
      {/* Render Mode */}
      <ToolbarButton
        icon={renderModeIcons[renderMode]}
        label={`Render mode: ${renderMode}`}
        onClick={cycleRenderMode}
        isDark={isDark}
      />

      <ToolbarDivider isDark={isDark} />

      {/* Views */}
      <div style={styles.dropdownContainer}>
        <ToolbarButton
          icon="📷"
          label="Standard views"
          onClick={() => setShowViewMenu(!showViewMenu)}
          active={showViewMenu}
          isDark={isDark}
        />
        {showViewMenu && (
          <DropdownMenu
            items={viewItems}
            onSelect={handleViewSelect}
            isDark={isDark}
          />
        )}
      </div>

      {/* Fit All */}
      <ToolbarButton
        icon="🔍"
        label="Fit all"
        onClick={onFitAll}
        isDark={isDark}
      />

      <ToolbarDivider isDark={isDark} />

      {/* Export */}
      <div style={styles.dropdownContainer}>
        <ToolbarButton
          icon="💾"
          label="Export"
          onClick={() => setShowExportMenu(!showExportMenu)}
          active={showExportMenu}
          isDark={isDark}
        />
        {showExportMenu && (
          <DropdownMenu
            items={exportItems}
            onSelect={handleExportSelect}
            isDark={isDark}
          />
        )}
      </div>

      <div style={styles.spacer} />

      {/* Settings */}
      <ToolbarButton
        icon="⚙️"
        label="Settings"
        onClick={onSettings}
        isDark={isDark}
      />

      {/* Fullscreen */}
      <ToolbarButton
        icon={isFullscreen ? '🗗' : '🗖'}
        label={isFullscreen ? 'Exit fullscreen' : 'Fullscreen'}
        onClick={onFullscreen}
        isDark={isDark}
      />

      {/* Hover styles */}
      <style>{`
        .toolbar-btn:hover:not(:disabled) {
          background-color: ${isDark ? '#444' : '#e0e0e0'} !important;
        }
        .toolbar-btn:active:not(:disabled) {
          background-color: ${isDark ? '#555' : '#ccc'} !important;
        }
        .dropdown-item:hover {
          background-color: ${isDark ? '#444' : '#f0f0f0'} !important;
        }
      `}</style>
    </div>
  );
}

export default Toolbar;
