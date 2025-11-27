/* tslint:disable */
/* eslint-disable */
/**
 * Initialize the WASM module (call once at startup)
 */
export function init(): void;
/**
 * Get the library version
 */
export function version(): string;
/**
 * Animation controller for JavaScript
 */
export class AnimationControllerWasm {
  free(): void;
  [Symbol.dispose](): void;
  constructor(frame_count: number);
  play(): void;
  pause(): void;
  stop(): void;
  next_frame(): void;
  prev_frame(): void;
  set_frame(frame: number): void;
  /**
   * Get normalized position [0, 1]
   */
  normalized_position(): number;
  readonly current_frame: number;
  readonly frame_count: number;
  fps: number;
  readonly is_playing: boolean;
  loop_enabled: boolean;
}
/**
 * Bounding box information
 */
export class BoundingBox {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Get the center of the bounding box
   */
  center(): Float32Array;
  /**
   * Get the size of the bounding box
   */
  size(): Float32Array;
  /**
   * Get the diagonal length
   */
  diagonal(): number;
  readonly min_x: number;
  readonly min_y: number;
  readonly min_z: number;
  readonly max_x: number;
  readonly max_y: number;
  readonly max_z: number;
}
/**
 * D3plot reader exposed to JavaScript
 */
export class D3plotReaderWasm {
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Create a reader from an ArrayBuffer
   */
  constructor(data: Uint8Array);
  /**
   * Create from multiple file buffers (for file families)
   *
   * buffers[0] = base file (d3plot)
   * buffers[1..] = continuation files (d3plot01, d3plot02, ...)
   */
  static from_buffers(buffers: Uint8Array[]): D3plotReaderWasm;
  /**
   * Get mesh information
   */
  get_mesh_info(): MeshInfo;
  /**
   * Get bounding box
   */
  get_bounding_box(): BoundingBox | undefined;
  /**
   * Get node coordinates as Float32Array [x0, y0, z0, x1, y1, z1, ...]
   * IMPORTANT: Uses copy_from to copy data to JS heap, avoiding WASM memory view issues
   */
  get_nodes(): Float32Array;
  /**
   * Get node IDs as Uint32Array
   */
  get_node_ids(): Uint32Array;
  /**
   * Get element connectivity as Uint32Array
   * Format: [elem_id, part_id, type, num_nodes, n0, n1, ..., elem_id, ...]
   */
  get_elements(): Uint32Array;
  /**
   * Get part information
   */
  get_parts(): PartInfo[];
  /**
   * Get part IDs
   */
  get_part_ids(): Uint32Array;
  /**
   * Get state count
   */
  get_state_count(): number;
  /**
   * Get state information
   */
  get_state_info(state_index: number): StateInfo | undefined;
  /**
   * Get time value for a state
   */
  get_time(state_index: number): number;
  /**
   * Get all time values
   */
  get_times(): Float64Array;
  /**
   * Get node displacements for a state [dx0, dy0, dz0, dx1, dy1, dz1, ...]
   * State data contains absolute coordinates (deformed positions).
   * This function computes actual displacements by subtracting initial positions.
   */
  get_displacements(state_index: number): Float32Array;
  /**
   * Get node velocities for a state
   */
  get_velocities(state_index: number): Float32Array;
  /**
   * Get node accelerations for a state
   */
  get_accelerations(state_index: number): Float32Array;
  /**
   * Get shell element data for a state (raw data)
   * The shell_data contains NV2D values per shell element
   */
  get_shell_data(state_index: number): Float32Array;
  /**
   * Get solid element data for a state (raw data)
   * The solid_data contains NV3D values per solid element
   */
  get_solid_data(state_index: number): Float32Array;
  /**
   * Get beam element data for a state (raw data)
   */
  get_beam_data(state_index: number): Float32Array;
  /**
   * Get deformed node positions for a state
   * Note: d3plot state data stores absolute coordinates (deformed positions), not displacements.
   * This is equivalent to IU=1 behavior in LS-DYNA - state data contains coordinates directly.
   */
  get_deformed_nodes(state_index: number): Float32Array;
  /**
   * Validate all state data and log any anomalies
   * Call this after loading to check data integrity
   */
  validate_all_states(): void;
  /**
   * Get displacement magnitude for a state
   * State data contains absolute coordinates (deformed positions).
   * Displacement = deformed_position - initial_position
   */
  get_displacement_magnitude(state_index: number): Float32Array;
  /**
   * Get smoothed node-averaged scalar values from element data
   * This converts element-based values (like stress) to node-based values
   * for smooth contour rendering.
   *
   * # Arguments
   * * `element_values` - Float32Array of element scalar values (one per element)
   *
   * # Returns
   * Float32Array of node scalar values (smoothly averaged at shared nodes)
   */
  get_smooth_node_scalars(element_values: Float32Array): Float32Array;
  /**
   * Get smooth normals computed by averaging face normals at each node
   */
  get_smooth_normals(): Float32Array;
  /**
   * Get smoothed shell data at nodes (for smooth contour rendering)
   * This smooths raw shell element data to node values
   */
  get_smooth_shell_data(state_index: number): Float32Array;
  /**
   * Get smoothed solid data at nodes
   */
  get_smooth_solid_data(state_index: number): Float32Array;
  /**
   * Export mesh to JSON format
   */
  to_json(): string;
}
/**
 * Mesh information exposed to JavaScript
 */
export class MeshInfo {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  readonly node_count: number;
  readonly element_count: number;
  readonly part_count: number;
  readonly solid_count: number;
  readonly shell_count: number;
  readonly beam_count: number;
}
/**
 * Part information exposed to JavaScript
 */
export class PartInfo {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  readonly id: number;
  readonly name: string | undefined;
  readonly element_count: number;
  readonly material_id: number;
}
/**
 * State information exposed to JavaScript
 */
export class StateInfo {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  readonly time: number;
  readonly has_displacement: boolean;
  readonly has_velocity: boolean;
  readonly has_acceleration: boolean;
  readonly has_stress: boolean;
  readonly has_strain: boolean;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly version: (a: number) => void;
  readonly meshinfo_part_count: (a: number) => number;
  readonly meshinfo_solid_count: (a: number) => number;
  readonly meshinfo_shell_count: (a: number) => number;
  readonly meshinfo_beam_count: (a: number) => number;
  readonly __wbg_stateinfo_free: (a: number, b: number) => void;
  readonly stateinfo_time: (a: number) => number;
  readonly stateinfo_has_displacement: (a: number) => number;
  readonly stateinfo_has_acceleration: (a: number) => number;
  readonly stateinfo_has_stress: (a: number) => number;
  readonly stateinfo_has_strain: (a: number) => number;
  readonly __wbg_boundingbox_free: (a: number, b: number) => void;
  readonly boundingbox_min_x: (a: number) => number;
  readonly boundingbox_min_y: (a: number) => number;
  readonly boundingbox_max_x: (a: number) => number;
  readonly boundingbox_max_y: (a: number) => number;
  readonly boundingbox_max_z: (a: number) => number;
  readonly boundingbox_center: (a: number, b: number) => void;
  readonly boundingbox_size: (a: number, b: number) => void;
  readonly boundingbox_diagonal: (a: number) => number;
  readonly __wbg_partinfo_free: (a: number, b: number) => void;
  readonly partinfo_name: (a: number, b: number) => void;
  readonly __wbg_d3plotreaderwasm_free: (a: number, b: number) => void;
  readonly d3plotreaderwasm_new: (a: number, b: number, c: number) => void;
  readonly d3plotreaderwasm_from_buffers: (a: number, b: number, c: number) => void;
  readonly d3plotreaderwasm_get_mesh_info: (a: number) => number;
  readonly d3plotreaderwasm_get_bounding_box: (a: number) => number;
  readonly d3plotreaderwasm_get_nodes: (a: number) => number;
  readonly d3plotreaderwasm_get_node_ids: (a: number) => number;
  readonly d3plotreaderwasm_get_elements: (a: number) => number;
  readonly d3plotreaderwasm_get_parts: (a: number, b: number) => void;
  readonly d3plotreaderwasm_get_part_ids: (a: number) => number;
  readonly d3plotreaderwasm_get_state_count: (a: number) => number;
  readonly d3plotreaderwasm_get_state_info: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_time: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_times: (a: number) => number;
  readonly d3plotreaderwasm_get_displacements: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_velocities: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_accelerations: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_shell_data: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_solid_data: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_beam_data: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_deformed_nodes: (a: number, b: number) => number;
  readonly d3plotreaderwasm_validate_all_states: (a: number) => void;
  readonly d3plotreaderwasm_get_displacement_magnitude: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_smooth_node_scalars: (a: number, b: number, c: number) => number;
  readonly d3plotreaderwasm_get_smooth_normals: (a: number) => number;
  readonly d3plotreaderwasm_get_smooth_shell_data: (a: number, b: number) => number;
  readonly d3plotreaderwasm_get_smooth_solid_data: (a: number, b: number) => number;
  readonly d3plotreaderwasm_to_json: (a: number, b: number) => void;
  readonly __wbg_animationcontrollerwasm_free: (a: number, b: number) => void;
  readonly animationcontrollerwasm_new: (a: number) => number;
  readonly animationcontrollerwasm_play: (a: number) => void;
  readonly animationcontrollerwasm_pause: (a: number) => void;
  readonly animationcontrollerwasm_stop: (a: number) => void;
  readonly animationcontrollerwasm_next_frame: (a: number) => void;
  readonly animationcontrollerwasm_prev_frame: (a: number) => void;
  readonly animationcontrollerwasm_set_frame: (a: number, b: number) => void;
  readonly animationcontrollerwasm_current_frame: (a: number) => number;
  readonly animationcontrollerwasm_frame_count: (a: number) => number;
  readonly animationcontrollerwasm_fps: (a: number) => number;
  readonly animationcontrollerwasm_set_fps: (a: number, b: number) => void;
  readonly animationcontrollerwasm_is_playing: (a: number) => number;
  readonly animationcontrollerwasm_loop_enabled: (a: number) => number;
  readonly animationcontrollerwasm_set_loop_enabled: (a: number, b: number) => void;
  readonly animationcontrollerwasm_normalized_position: (a: number) => number;
  readonly partinfo_id: (a: number) => number;
  readonly partinfo_element_count: (a: number) => number;
  readonly partinfo_material_id: (a: number) => number;
  readonly meshinfo_node_count: (a: number) => number;
  readonly meshinfo_element_count: (a: number) => number;
  readonly boundingbox_min_z: (a: number) => number;
  readonly stateinfo_has_velocity: (a: number) => number;
  readonly __wbg_meshinfo_free: (a: number, b: number) => void;
  readonly init: () => void;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;
/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
