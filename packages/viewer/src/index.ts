/**
 * @koodyna/viewer
 *
 * High-performance LS-DYNA d3plot viewer component for React
 *
 * @example
 * ```tsx
 * import { D3plotViewer } from '@koodyna/viewer';
 * import '@koodyna/viewer/styles.css';
 *
 * function App() {
 *   return (
 *     <D3plotViewer
 *       source="https://example.com/model.d3plot"
 *       contourVariable="von_mises_stress"
 *       colorMap="jet"
 *     />
 *   );
 * }
 * ```
 */

// Main component
export { D3plotViewer } from './D3plotViewer';
export type {
  D3plotViewerProps,
  ContourVariable,
  ColorMapType,
  SectionPlane,
} from './types';

// Individual components (for custom layouts)
export {
  Viewport,
  ContourPanel,
  PartTree,
  Timeline,
  SectionPanel,
  ColorLegend,
  CompactColorLegend,
  Toolbar,
  MultiViewport,
  SyncedViewport,
  useSyncedViewport,
} from './components';
export type {
  ViewportProps,
  ViewportRef,
  CameraState,
  PickResult,
  StandardView,
  ContourPanelProps,
  PartTreeProps,
  TimelineProps,
  SectionPanelProps,
  ColorLegendProps,
  ToolbarProps,
  MultiViewportProps,
  ViewportConfig,
  LayoutMode,
  SyncedViewportProps,
  SyncedViewportRef,
} from './components';

// Context (for multi-viewport synchronization)
export {
  ViewportSyncProvider,
  useViewportSync,
  useViewportState,
} from './context';
export type {
  SyncMode,
  ViewportState,
  SyncState,
  SyncActions,
  ViewportSyncContextValue,
  ViewportSyncProviderProps,
} from './context';

// Hooks (for programmatic control)
export { useD3plot } from './hooks/useD3plot';
// export { useViewer } from './hooks/useViewer';
// export { useContour } from './hooks/useContour';
// export { useAnimation } from './hooks/useAnimation';
// export { useCamera } from './hooks/useCamera';

// Loaders (for different data sources)
export { loadFromFile } from './loaders/FileLoader';
export { loadFromUrl } from './loaders/UrlLoader';
export { loadFromBuffer } from './loaders/BufferLoader';

// Types
export type { MeshInfo, PartInfo, StateInfo } from './types';
