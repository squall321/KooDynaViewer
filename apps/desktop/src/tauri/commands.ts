/**
 * Tauri Command Bindings
 *
 * TypeScript interfaces and invoke wrappers for Rust backend commands
 */

import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

// ============================================================================
// Types
// ============================================================================

export interface MeshInfo {
  node_count: number;
  element_count: number;
  part_count: number;
  state_count: number;
  title: string;
}

export interface PartInfo {
  id: number;
  name: string;
  element_count: number;
  material_id: number;
}

export interface BoundingBox {
  min: [number, number, number];
  max: [number, number, number];
}

export interface LoadProgress {
  stage: 'reading' | 'parsing' | 'processing';
  current: number;
  total: number;
  message: string;
}

// ============================================================================
// File Operations
// ============================================================================

/**
 * Open file dialog to select a d3plot file
 */
export async function openFileDialog(): Promise<string | null> {
  const result = await open({
    multiple: false,
    directory: false,
    filters: [
      {
        name: 'D3PLOT Files',
        extensions: ['d3plot', '*'],
      },
    ],
  });

  if (typeof result === 'string') {
    return result;
  }
  return null;
}

/**
 * Open folder dialog to select a directory containing d3plot files
 */
export async function openFolderDialog(): Promise<string | null> {
  const result = await open({
    multiple: false,
    directory: true,
  });

  if (typeof result === 'string') {
    return result;
  }
  return null;
}

// ============================================================================
// Backend Commands
// ============================================================================

/**
 * Load a d3plot file from the filesystem
 */
export async function loadD3plot(filePath: string): Promise<MeshInfo> {
  return await invoke<MeshInfo>('load_d3plot', { filePath });
}

/**
 * Close the currently loaded file
 */
export async function closeFile(): Promise<void> {
  return await invoke('close_file');
}

/**
 * Get mesh information for the loaded file
 */
export async function getMeshInfo(): Promise<MeshInfo | null> {
  return await invoke<MeshInfo | null>('get_mesh_info');
}

/**
 * Get list of parts in the model
 */
export async function getParts(): Promise<PartInfo[]> {
  return await invoke<PartInfo[]>('get_parts');
}

/**
 * Get node coordinates (flattened Float32Array: [x1,y1,z1, x2,y2,z2, ...])
 */
export async function getNodes(): Promise<Float32Array> {
  const data = await invoke<number[]>('get_nodes');
  return new Float32Array(data);
}

/**
 * Get element connectivity (flattened Uint32Array)
 */
export async function getElements(): Promise<Uint32Array> {
  const data = await invoke<number[]>('get_elements');
  return new Uint32Array(data);
}

/**
 * Get element part IDs
 */
export async function getElementPartIds(): Promise<Uint32Array> {
  const data = await invoke<number[]>('get_element_part_ids');
  return new Uint32Array(data);
}

/**
 * Get total number of states (frames)
 */
export async function getStateCount(): Promise<number> {
  return await invoke<number>('get_state_count');
}

/**
 * Get node displacements for a specific state
 */
export async function getDisplacements(stateIndex: number): Promise<Float32Array> {
  const data = await invoke<number[]>('get_displacements', { stateIndex });
  return new Float32Array(data);
}

/**
 * Get deformed node coordinates (original + displacement)
 */
export async function getDeformedNodes(stateIndex: number): Promise<Float32Array> {
  const data = await invoke<number[]>('get_deformed_nodes', { stateIndex });
  return new Float32Array(data);
}

/**
 * Get Von Mises stress for a specific state
 */
export async function getVonMisesStress(stateIndex: number): Promise<Float32Array> {
  const data = await invoke<number[]>('get_von_mises_stress', { stateIndex });
  return new Float32Array(data);
}

/**
 * Get plastic strain for a specific state
 */
export async function getPlasticStrain(stateIndex: number): Promise<Float32Array> {
  const data = await invoke<number[]>('get_plastic_strain', { stateIndex });
  return new Float32Array(data);
}

/**
 * Get bounding box of the model
 */
export async function getBoundingBox(): Promise<BoundingBox> {
  return await invoke<BoundingBox>('get_bounding_box');
}

/**
 * Get state time value
 */
export async function getStateTime(stateIndex: number): Promise<number> {
  return await invoke<number>('get_state_time', { stateIndex });
}

/**
 * Export current view as screenshot
 */
export async function saveScreenshot(filePath: string, format: 'png' | 'jpg'): Promise<void> {
  return await invoke('save_screenshot', { filePath, format });
}

/**
 * Export mesh to OBJ format
 */
export async function exportToObj(filePath: string, stateIndex?: number): Promise<void> {
  return await invoke('export_to_obj', { filePath, stateIndex });
}

/**
 * Export mesh to STL format
 */
export async function exportToStl(filePath: string, stateIndex?: number): Promise<void> {
  return await invoke('export_to_stl', { filePath, stateIndex });
}

/**
 * Export data to CSV format
 */
export async function exportToCsv(
  filePath: string,
  variable: string,
  stateIndex: number
): Promise<void> {
  return await invoke('export_to_csv', { filePath, variable, stateIndex });
}
