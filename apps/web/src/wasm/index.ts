/**
 * WASM module wrapper for KooDynaViewer
 *
 * Provides TypeScript interface for the Rust WASM bindings
 */

// Type definitions matching Rust WASM exports
export interface WasmMeshInfo {
  node_count: number;
  element_count: number;
  part_count: number;
  solid_count: number;
  shell_count: number;
  beam_count: number;
}

export interface WasmStateInfo {
  time: number;
  has_displacement: boolean;
  has_velocity: boolean;
  has_acceleration: boolean;
  has_stress: boolean;
  has_strain: boolean;
}

export interface WasmBoundingBox {
  min_x: number;
  min_y: number;
  min_z: number;
  max_x: number;
  max_y: number;
  max_z: number;
  center(): number[];
  size(): number[];
  diagonal(): number;
}

export interface WasmPartInfo {
  id: number;
  name: string | null;
  element_count: number;
  material_id: number;
}

export interface WasmD3plotReader {
  get_mesh_info(): WasmMeshInfo;
  get_bounding_box(): WasmBoundingBox | undefined;
  get_nodes(): Float32Array;
  get_node_ids(): Uint32Array;
  get_elements(): Uint32Array;
  get_parts(): WasmPartInfo[];
  get_part_ids(): Uint32Array;
  get_state_count(): number;
  get_state_info(state_index: number): WasmStateInfo | undefined;
  get_time(state_index: number): number;
  get_times(): Float64Array;
  get_displacements(state_index: number): Float32Array;
  get_velocities(state_index: number): Float32Array;
  get_accelerations(state_index: number): Float32Array;
  get_shell_data(state_index: number): Float32Array;
  get_solid_data(state_index: number): Float32Array;
  get_beam_data(state_index: number): Float32Array;
  get_deformed_nodes(state_index: number): Float32Array;
  get_displacement_magnitude(state_index: number): Float32Array;
  get_smooth_shell_data(state_index: number): Float32Array;
  get_smooth_solid_data(state_index: number): Float32Array;
  get_von_mises_stress(state_index: number): Float32Array;
  get_plastic_strain(state_index: number): Float32Array;
  to_json(): string;
  free(): void;
}

export interface WasmAnimationController {
  play(): void;
  pause(): void;
  stop(): void;
  next_frame(): void;
  prev_frame(): void;
  set_frame(frame: number): void;
  current_frame: number;
  frame_count: number;
  fps: number;
  is_playing: boolean;
  loop_enabled: boolean;
  normalized_position(): number;
  free(): void;
}

export interface WasmModule {
  init(): void;
  version(): string;
  D3plotReaderWasm: {
    new (data: Uint8Array): WasmD3plotReader;
    from_buffers(buffers: Uint8Array[]): WasmD3plotReader;
  };
  AnimationControllerWasm: new (frame_count: number) => WasmAnimationController;
}

let wasmModule: WasmModule | null = null;
let initPromise: Promise<WasmModule> | null = null;

/**
 * Initialize the WASM module
 */
export async function initWasm(): Promise<WasmModule> {
  if (wasmModule) {
    return wasmModule;
  }

  if (initPromise) {
    return initPromise;
  }

  initPromise = (async () => {
    try {
      // Dynamic import of the WASM module
      const wasm = await import('@koodyna/wasm');
      await wasm.default();
      wasm.init();
      wasmModule = wasm as unknown as WasmModule;
      console.log(`KooDyna WASM initialized, version: ${wasm.version()}`);
      return wasmModule;
    } catch (error) {
      console.error('Failed to initialize WASM module:', error);
      throw error;
    }
  })();

  return initPromise;
}

/**
 * Get the initialized WASM module (throws if not initialized)
 */
export function getWasm(): WasmModule {
  if (!wasmModule) {
    throw new Error('WASM module not initialized. Call initWasm() first.');
  }
  return wasmModule;
}

/**
 * Check if WASM is initialized
 */
export function isWasmInitialized(): boolean {
  return wasmModule !== null;
}

/**
 * Create a D3plotReader from a File
 */
export async function createReaderFromFile(file: File): Promise<WasmD3plotReader> {
  const wasm = await initWasm();
  const buffer = await file.arrayBuffer();
  const data = new Uint8Array(buffer);
  return new wasm.D3plotReaderWasm(data);
}

/**
 * Create a D3plotReader from a URL
 */
export async function createReaderFromUrl(
  url: string,
  onProgress?: (loaded: number, total: number) => void
): Promise<WasmD3plotReader> {
  const wasm = await initWasm();

  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Failed to fetch: ${response.statusText}`);
  }

  const contentLength = response.headers.get('content-length');
  const total = contentLength ? parseInt(contentLength, 10) : 0;

  if (!response.body) {
    const buffer = await response.arrayBuffer();
    return new wasm.D3plotReaderWasm(new Uint8Array(buffer));
  }

  // Stream the response for progress tracking
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let loaded = 0;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;

    chunks.push(value);
    loaded += value.length;
    onProgress?.(loaded, total);
  }

  // Combine chunks
  const data = new Uint8Array(loaded);
  let offset = 0;
  for (const chunk of chunks) {
    data.set(chunk, offset);
    offset += chunk.length;
  }

  return new wasm.D3plotReaderWasm(data);
}

/**
 * Create a D3plotReader from an ArrayBuffer
 */
export async function createReaderFromBuffer(buffer: ArrayBuffer): Promise<WasmD3plotReader> {
  const wasm = await initWasm();
  return new wasm.D3plotReaderWasm(new Uint8Array(buffer));
}

/**
 * Create a D3plotReader from multiple Files (d3plot family)
 * Files should be sorted: base file first, then d3plot01, d3plot02, etc.
 */
export async function createReaderFromFiles(files: File[]): Promise<WasmD3plotReader> {
  const wasm = await initWasm();

  if (files.length === 0) {
    throw new Error('No files provided');
  }

  // Calculate total size for progress reporting
  const totalSize = files.reduce((sum, f) => sum + f.size, 0);
  console.log(`Loading ${files.length} d3plot file(s), total size: ${(totalSize / 1024 / 1024).toFixed(1)} MB`);

  // Load all files into buffers
  const buffers: Uint8Array[] = [];
  let loadedSize = 0;

  for (let i = 0; i < files.length; i++) {
    const file = files[i];
    console.log(`  [${i + 1}/${files.length}] Loading: ${file.name} (${(file.size / 1024 / 1024).toFixed(1)} MB)`);

    const buffer = await file.arrayBuffer();
    buffers.push(new Uint8Array(buffer));

    loadedSize += file.size;
    console.log(`  Progress: ${((loadedSize / totalSize) * 100).toFixed(0)}%`);
  }

  console.log(`All files loaded, parsing d3plot data...`);

  // Use from_buffers to parse all files
  if (buffers.length === 1) {
    // Single file - use constructor
    return new wasm.D3plotReaderWasm(buffers[0]);
  } else {
    // Multiple files - use from_buffers
    return wasm.D3plotReaderWasm.from_buffers(buffers);
  }
}
