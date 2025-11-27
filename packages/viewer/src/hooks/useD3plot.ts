/**
 * Hook for loading and managing d3plot data
 */

import { useState, useCallback } from 'react';
import type { DataSource, D3plotData } from '../types';
import { loadFromFile } from '../loaders/FileLoader';
import { loadFromUrl } from '../loaders/UrlLoader';
import { loadFromBuffer } from '../loaders/BufferLoader';

interface UseD3plotResult {
  /** Loaded d3plot data */
  data: D3plotData | null;

  /** Loading state */
  loading: boolean;

  /** Loading progress (0-1) */
  progress: number;

  /** Error if loading failed */
  error: Error | null;

  /** Load data from a source */
  load: (source: DataSource) => Promise<void>;

  /** Reset/clear data */
  reset: () => void;
}

/**
 * Hook for loading and managing d3plot data
 *
 * @example
 * ```tsx
 * function MyViewer() {
 *   const { data, loading, error, load } = useD3plot();
 *
 *   const handleDrop = (file: File) => {
 *     load(file);
 *   };
 *
 *   if (loading) return <div>Loading...</div>;
 *   if (error) return <div>Error: {error.message}</div>;
 *   if (data) return <div>Loaded {data.mesh.nodeCount} nodes</div>;
 *   return <div>Drop a file to load</div>;
 * }
 * ```
 */
export function useD3plot(): UseD3plotResult {
  const [data, setData] = useState<D3plotData | null>(null);
  const [loading, setLoading] = useState(false);
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState<Error | null>(null);

  const load = useCallback(async (source: DataSource) => {
    setLoading(true);
    setProgress(0);
    setError(null);
    setData(null);

    try {
      let result: D3plotData;

      const onProgress = (loaded: number, total: number) => {
        if (total > 0) {
          setProgress(loaded / total);
        }
      };

      if (typeof source === 'string') {
        // URL
        result = await loadFromUrl(source, { onProgress });
      } else if (source instanceof File) {
        // File object
        result = await loadFromFile(source, { onProgress });
      } else if (source instanceof ArrayBuffer) {
        // ArrayBuffer
        result = await loadFromBuffer(source);
      } else {
        throw new Error('Unsupported data source type');
      }

      setData(result);
      setProgress(1);
    } catch (err) {
      const error = err instanceof Error ? err : new Error(String(err));
      setError(error);
      throw error;
    } finally {
      setLoading(false);
    }
  }, []);

  const reset = useCallback(() => {
    setData(null);
    setLoading(false);
    setProgress(0);
    setError(null);
  }, []);

  return {
    data,
    loading,
    progress,
    error,
    load,
    reset,
  };
}
