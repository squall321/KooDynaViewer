/**
 * File loader for d3plot files
 */

import type { D3plotData, LoaderOptions } from '../types';
import { loadFromBuffer } from './BufferLoader';

/**
 * Load d3plot data from a File object
 *
 * @param file - File object (from file input or drag & drop)
 * @param options - Loader options
 * @returns Parsed d3plot data
 *
 * @example
 * ```tsx
 * const handleDrop = async (event: DragEvent) => {
 *   const file = event.dataTransfer.files[0];
 *   const data = await loadFromFile(file, {
 *     onProgress: (loaded, total) => console.log(`${loaded}/${total}`)
 *   });
 * };
 * ```
 */
export async function loadFromFile(
  file: File,
  options: LoaderOptions = {}
): Promise<D3plotData> {
  const { onProgress, signal } = options;

  // Check for cancellation
  if (signal?.aborted) {
    throw new DOMException('Load cancelled', 'AbortError');
  }

  // Read file as ArrayBuffer
  const buffer = await readFileAsArrayBuffer(file, onProgress, signal);

  // Parse the buffer
  return loadFromBuffer(buffer);
}

/**
 * Read a File as ArrayBuffer with progress tracking
 */
async function readFileAsArrayBuffer(
  file: File,
  onProgress?: (loaded: number, total: number) => void,
  signal?: AbortSignal
): Promise<ArrayBuffer> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();

    // Handle abort signal
    if (signal) {
      signal.addEventListener('abort', () => {
        reader.abort();
        reject(new DOMException('Load cancelled', 'AbortError'));
      });
    }

    reader.onprogress = (event) => {
      if (event.lengthComputable) {
        onProgress?.(event.loaded, event.total);
      }
    };

    reader.onload = () => {
      if (reader.result instanceof ArrayBuffer) {
        resolve(reader.result);
      } else {
        reject(new Error('Failed to read file as ArrayBuffer'));
      }
    };

    reader.onerror = () => {
      reject(new Error(`Failed to read file: ${reader.error?.message}`));
    };

    reader.readAsArrayBuffer(file);
  });
}
