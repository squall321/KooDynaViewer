/**
 * Type definitions for @koodyna/viewer
 */

// === Data Source Types ===

/** Supported data source types */
export type DataSource = File | string | ArrayBuffer;

// === Component Props ===

/** Main viewer component props */
export interface D3plotViewerProps {
  /** Data source: File object, URL string, or ArrayBuffer */
  source: DataSource;

  /** Viewer width (default: '100%') */
  width?: string | number;

  /** Viewer height (default: '100%') */
  height?: string | number;

  /** Color theme (default: 'dark') */
  theme?: 'light' | 'dark';

  /** Contour variable to display */
  contourVariable?: ContourVariable;

  /** Color map for contour visualization */
  colorMap?: ColorMapType;

  /** Value range for contour (default: 'auto') */
  contourRange?: { min: number; max: number } | 'auto';

  /** Section cutting planes */
  sectionPlanes?: SectionPlane[];

  /** Initial frame index (default: 0) */
  initialFrame?: number;

  /** Auto-play animation on load (default: false) */
  autoPlay?: boolean;

  /** Animation frames per second (default: 30) */
  fps?: number;

  /** Show toolbar (default: true) */
  showToolbar?: boolean;

  /** Show timeline (default: true) */
  showTimeline?: boolean;

  /** Show part tree (default: true) */
  showPartTree?: boolean;

  /** Show contour panel (default: true) */
  showContourPanel?: boolean;

  /** Show color legend (default: true) */
  showColorLegend?: boolean;

  /** Callback when data is loaded */
  onLoad?: (info: MeshInfo) => void;

  /** Callback on error */
  onError?: (error: Error) => void;

  /** Callback when frame changes */
  onFrameChange?: (frame: number, time: number) => void;

  /** Callback when a part is selected */
  onPartSelect?: (partId: number) => void;

  /** Callback when a node is selected */
  onNodeSelect?: (nodeId: number, position: [number, number, number]) => void;
}

// === Contour Types ===

/** Available contour variables */
export type ContourVariable =
  | 'displacement_x'
  | 'displacement_y'
  | 'displacement_z'
  | 'displacement_mag'
  | 'velocity_x'
  | 'velocity_y'
  | 'velocity_z'
  | 'velocity_mag'
  | 'acceleration_x'
  | 'acceleration_y'
  | 'acceleration_z'
  | 'acceleration_mag'
  | 'stress_xx'
  | 'stress_yy'
  | 'stress_zz'
  | 'stress_xy'
  | 'stress_yz'
  | 'stress_zx'
  | 'von_mises_stress'
  | 'principal_stress_1'
  | 'principal_stress_2'
  | 'principal_stress_3'
  | 'plastic_strain'
  | 'effective_strain';

/** Available color maps */
export type ColorMapType =
  | 'jet'
  | 'viridis'
  | 'plasma'
  | 'rainbow'
  | 'coolwarm'
  | 'grayscale';

// === Section Plane ===

/** Section cutting plane definition */
export interface SectionPlane {
  /** Plane origin point */
  origin: [number, number, number];

  /** Plane normal vector */
  normal: [number, number, number];

  /** Is this plane enabled? */
  enabled: boolean;
}

// === Data Info Types ===

/** Mesh information */
export interface MeshInfo {
  /** Number of nodes */
  nodeCount: number;

  /** Number of elements (all types) */
  elementCount: number;

  /** Number of parts */
  partCount: number;

  /** Number of states (timesteps) */
  stateCount: number;

  /** Bounding box */
  boundingBox: {
    min: [number, number, number];
    max: [number, number, number];
  };

  /** Available variables */
  availableVariables: ContourVariable[];
}

/** Part information */
export interface PartInfo {
  /** Part ID (1-indexed) */
  id: number;

  /** Part name (if available) */
  name: string | null;

  /** Number of elements in this part */
  elementCount: number;

  /** Is this part visible? */
  visible: boolean;
}

/** State information */
export interface StateInfo {
  /** State index (0-indexed) */
  index: number;

  /** Simulation time */
  time: number;
}

// === D3plot Data Types ===

/** Parsed d3plot data */
export interface D3plotData {
  /** Mesh geometry */
  mesh: {
    /** Node coordinates (flat array: x1, y1, z1, x2, y2, z2, ...) */
    nodes: Float32Array;

    /** Element connectivity (flat array with element indices) */
    elements: Uint32Array;

    /** Part definitions */
    parts: PartInfo[];

    /** Total node count */
    nodeCount: number;

    /** Total element count */
    elementCount: number;
  };

  /** State data for each timestep */
  states: StateDataJs[];
}

/** State data for JavaScript */
export interface StateDataJs {
  /** Simulation time */
  time: number;

  /** Node displacements (flat array: dx1, dy1, dz1, ...) */
  displacement?: Float32Array;

  /** Node velocities */
  velocity?: Float32Array;

  /** Node accelerations */
  acceleration?: Float32Array;

  /** Element stress data */
  stress?: Float32Array;

  /** Element strain data */
  strain?: Float32Array;
}

// === Loader Types ===

/** Progress callback */
export type ProgressCallback = (loaded: number, total: number) => void;

/** Loader options */
export interface LoaderOptions {
  /** Progress callback */
  onProgress?: ProgressCallback;

  /** Abort signal for cancellation */
  signal?: AbortSignal;
}
