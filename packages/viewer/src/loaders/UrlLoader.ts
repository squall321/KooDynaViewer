/**
 * URL loader for d3plot files
 */

import type { D3plotData, LoaderOptions } from '../types';
import { loadFromBuffer } from './BufferLoader';

/**
 * Load d3plot data from a URL
 *
 * @param url - URL to fetch the d3plot file from
 * @param options - Loader options
 * @returns Parsed d3plot data
 *
 * @example
 * ```tsx
 * const data = await loadFromUrl('https://example.com/model.d3plot', {
 *   onProgress: (loaded, total) => console.log(`${loaded}/${total}`)
 * });
 * ```
 */
export async function loadFromUrl(
  url: string,
  options: LoaderOptions = {}
): Promise<D3plotData> {
  const { onProgress, signal } = options;

  const response = await fetch(url, { signal });

  if (!response.ok) {
    throw new Error(`Failed to fetch: ${response.status} ${response.statusText}`);
  }

  // Get content length for progress tracking
  const contentLength = response.headers.get('Content-Length');
  const total = contentLength ? parseInt(contentLength, 10) : 0;

  // Check if we can stream the response
  if (!response.body) {
    // Fallback: read entire response at once
    const buffer = await response.arrayBuffer();
    onProgress?.(buffer.byteLength, buffer.byteLength);
    return loadFromBuffer(buffer);
  }

  // Stream the response with progress tracking
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let loaded = 0;

  while (true) {
    const { done, value } = await reader.read();

    if (done) {
      break;
    }

    chunks.push(value);
    loaded += value.length;
    onProgress?.(loaded, total);
  }

  // Combine chunks into single buffer
  const buffer = new Uint8Array(loaded);
  let offset = 0;
  for (const chunk of chunks) {
    buffer.set(chunk, offset);
    offset += chunk.length;
  }

  // Parse the buffer
  return loadFromBuffer(buffer.buffer);
}
