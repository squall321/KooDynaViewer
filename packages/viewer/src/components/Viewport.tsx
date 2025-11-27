/**
 * Viewport component - WebGPU canvas for 3D rendering
 */

import React, {
  useEffect,
  useRef,
  useImperativeHandle,
  forwardRef,
  useCallback,
  useState,
} from 'react';

export interface ViewportProps {
  /** Mesh data: nodes as Float32Array (x,y,z triplets) */
  nodes?: Float32Array;
  /** Element connectivity as Uint32Array */
  elements?: Uint32Array;
  /** Part IDs for each element */
  partIds?: Uint32Array;
  /** Scalar values for contour visualization */
  scalars?: Float32Array;
  /** Contour range [min, max] */
  contourRange?: [number, number];
  /** Color map type */
  colorMap?: string;
  /** Background color */
  backgroundColor?: [number, number, number, number];
  /** Wireframe mode */
  wireframe?: boolean;
  /** Show edges */
  showEdges?: boolean;
  /** Part visibility map */
  partVisibility?: Map<number, boolean>;
  /** Section planes */
  sectionPlanes?: Array<{
    origin: [number, number, number];
    normal: [number, number, number];
    enabled: boolean;
  }>;
  /** Camera change callback */
  onCameraChange?: (camera: CameraState) => void;
  /** Pick callback */
  onPick?: (result: PickResult | null) => void;
  /** Context ready callback */
  onReady?: () => void;
  /** Debug log callback */
  onLog?: (message: string) => void;
  /** Error callback for WebGPU issues */
  onError?: (error: string) => void;
}

export interface CameraState {
  position: [number, number, number];
  target: [number, number, number];
  up: [number, number, number];
  fov: number;
  near: number;
  far: number;
}

export interface PickResult {
  type: 'node' | 'element' | 'part';
  id: number;
  position: [number, number, number];
  distance: number;
}

export interface ViewportRef {
  /** Reset camera to fit all geometry */
  fitAll: () => void;
  /** Set standard view */
  setView: (view: StandardView) => void;
  /** Get current camera state */
  getCamera: () => CameraState;
  /** Set camera state */
  setCamera: (state: CameraState) => void;
  /** Take screenshot */
  screenshot: (format?: 'png' | 'jpeg') => Promise<Blob>;
  /** Get WebGPU context */
  getContext: () => GPUCanvasContext | null;
}

export type StandardView =
  | 'front'
  | 'back'
  | 'left'
  | 'right'
  | 'top'
  | 'bottom'
  | 'isometric';

interface WebGPUState {
  adapter: GPUAdapter;  // Keep reference to prevent GC
  device: GPUDevice;
  context: GPUCanvasContext;
  format: GPUTextureFormat;
  pipeline: GPURenderPipeline;
  depthTexture: GPUTexture;
  vertexBuffer: GPUBuffer | null;
  indexBuffer: GPUBuffer | null;
  uniformBuffer: GPUBuffer;
  bindGroup: GPUBindGroup;
  indexCount: number;
  _loggedNoDraw?: boolean;
}

// Global reference to prevent WebGPU adapter/device from being garbage collected
// This is a workaround for a Dawn/WebGPU bug where the instance gets GC'd
let globalWebGPURef: { adapter: GPUAdapter; device: GPUDevice; gpu: GPU } | null = null;

// Keep navigator.gpu reference globally to prevent instance loss
const globalGPU = typeof navigator !== 'undefined' ? navigator.gpu : null;

// Track device lost count to prevent infinite retry loops
let deviceLostCount = 0;
const MAX_DEVICE_LOST_RETRIES = 3;


/**
 * Viewport - WebGPU-based 3D rendering canvas
 */
export const Viewport = forwardRef<ViewportRef, ViewportProps>(function Viewport(
  {
    nodes,
    elements,
    partIds,
    scalars,
    contourRange,
    colorMap = 'jet',
    backgroundColor = [0.1, 0.1, 0.1, 1.0],
    wireframe = false,
    showEdges = false,
    partVisibility,
    sectionPlanes,
    onCameraChange,
    onPick,
    onReady,
    onLog,
    onError,
  },
  ref
) {
  const log = (msg: string) => {
    console.log(`[Viewport] ${msg}`);
    onLog?.(msg);
  };

  const reportError = (error: string) => {
    log(`ERROR: ${error}`);
    onError?.(error);
  };
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const gpuStateRef = useRef<WebGPUState | null>(null);
  const animationFrameRef = useRef<number>(0);
  const canvasIdRef = useRef(`webgpu-canvas-${Math.random().toString(36).substr(2, 9)}`);
  const [isReady, setIsReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Camera state
  const cameraRef = useRef<CameraState>({
    position: [0, 0, 5],
    target: [0, 0, 0],
    up: [0, 1, 0],
    fov: 45,
    near: 0.1,
    far: 1000,
  });

  // Mouse interaction state
  const mouseRef = useRef({
    isDown: false,
    button: 0,
    lastX: 0,
    lastY: 0,
  });

  // Store background color in ref to avoid render loop restart
  const backgroundColorRef = useRef(backgroundColor);

  // Track device lost state
  const deviceLostRef = useRef(false);

  // Track render request for on-demand rendering
  const needsRenderRef = useRef(true);
  const frameCountRef = useRef(0);

  // Initialize WebGPU
  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container) {
      return;
    }

    let resizeObserver: ResizeObserver | null = null;
    let initialized = false;
    let cancelled = false;

    const initWebGPU = async (width: number, height: number) => {
      if (initialized || cancelled) return;
      log(`initWebGPU called with size: ${width.toFixed(0)} x ${height.toFixed(0)}, canvasId: ${canvas.id}`);

      if (width === 0 || height === 0) {
        log('Container has zero size, waiting for resize...');
        return;
      }

      initialized = true;
      if (resizeObserver) {
        resizeObserver.disconnect();
        resizeObserver = null;
      }

      // Set initial canvas size
      const dpr = window.devicePixelRatio || 1;
      canvas.width = Math.max(1, Math.floor(width * dpr));
      canvas.height = Math.max(1, Math.floor(height * dpr));

      // Check WebGPU support
      if (!navigator.gpu) {
        const errMsg = 'WebGPU is not supported in this browser';
        setError(errMsg);
        reportError(errMsg);
        return;
      }

      try {
        // Request fresh adapter and device
        log('Requesting GPU adapter...');
        const adapter = await navigator.gpu.requestAdapter();
        if (!adapter) {
          const errMsg = 'Failed to get WebGPU adapter';
          setError(errMsg);
          reportError(errMsg);
          return;
        }

        log('Requesting GPU device...');
        const device = await adapter.requestDevice();

        // Store global reference to prevent garbage collection (Dawn/WebGPU bug workaround)
        // Also store navigator.gpu reference
        globalWebGPURef = { adapter, device, gpu: navigator.gpu };
        // Also attach to window for extra protection against GC
        (window as any).__webgpuRef = globalWebGPURef;
        log('Global WebGPU reference set to prevent GC (stored in window.__webgpuRef)');

        // Listen for device lost - will trigger re-initialization if retries available
        device.lost.then((info) => {
          log(`ERROR: GPU device lost! reason=${info.reason}, message=${info.message}`);
          deviceLostCount++;
          log(`Device lost count: ${deviceLostCount}/${MAX_DEVICE_LOST_RETRIES}`);

          // Clear global ref on device loss
          if (globalWebGPURef?.device === device) {
            globalWebGPURef = null;
          }

          if (deviceLostCount < MAX_DEVICE_LOST_RETRIES) {
            log('Attempting to re-initialize WebGPU...');
            // Reset state to trigger re-initialization
            gpuStateRef.current = null;
            initialized = false;
            setIsReady(false);
            // Delay re-init slightly to allow cleanup
            setTimeout(() => {
              const rect = container.getBoundingClientRect();
              initWebGPU(rect.width, rect.height);
            }, 100);
          } else {
            const errMsg = 'WebGPU device lost repeatedly. Please reload the page.';
            log(errMsg);
            setError(errMsg);
            reportError('Device lost - hardware acceleration may be disabled');
          }
        });

        const context = canvas.getContext('webgpu');
        if (!context) {
          const errMsg = 'Failed to get WebGPU context';
          setError(errMsg);
          reportError(errMsg);
          return;
        }

        log(`Got WebGPU context for canvas id=${canvas.id}`);

        log('Configuring canvas context...');
        const format = navigator.gpu.getPreferredCanvasFormat();
        context.configure({
          device,
          format,
          alphaMode: 'opaque',
        });

        // Create shader module
        log('Creating shader module...');
        const shaderModule = device.createShaderModule({
          label: 'Mesh Shader',
          code: MESH_SHADER,
        });

        // Create uniform buffer
        const uniformBuffer = device.createBuffer({
          size: 256, // MVP matrix + light + color
          usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
        });

        // Create bind group layout
        const bindGroupLayout = device.createBindGroupLayout({
          entries: [
            {
              binding: 0,
              visibility: GPUShaderStage.VERTEX | GPUShaderStage.FRAGMENT,
              buffer: { type: 'uniform' },
            },
          ],
        });

        // Create bind group
        log('Creating bind group...');
        const bindGroup = device.createBindGroup({
          layout: bindGroupLayout,
          entries: [
            {
              binding: 0,
              resource: { buffer: uniformBuffer },
            },
          ],
        });

        // Create pipeline layout
        log('Creating pipeline...');
        const pipelineLayout = device.createPipelineLayout({
          bindGroupLayouts: [bindGroupLayout],
        });

        // Create render pipeline
        const pipeline = device.createRenderPipeline({
          layout: pipelineLayout,
          vertex: {
            module: shaderModule,
            entryPoint: 'vs_main',
            buffers: [
              {
                arrayStride: 40, // 3 pos + 3 normal + 4 color = 10 floats
                attributes: [
                  { shaderLocation: 0, offset: 0, format: 'float32x3' }, // position
                  { shaderLocation: 1, offset: 12, format: 'float32x3' }, // normal
                  { shaderLocation: 2, offset: 24, format: 'float32x4' }, // color
                ],
              },
            ],
          },
          fragment: {
            module: shaderModule,
            entryPoint: 'fs_main',
            targets: [{ format }],
          },
          primitive: {
            topology: wireframe ? 'line-list' : 'triangle-list',
            cullMode: 'none',  // Disable culling to see both sides
          },
          depthStencil: {
            format: 'depth24plus',
            depthWriteEnabled: true,
            depthCompare: 'less',
          },
        });

        // Create depth texture with guaranteed minimum size
        const depthTexture = device.createTexture({
          size: [Math.max(1, canvas.width), Math.max(1, canvas.height)],
          format: 'depth24plus',
          usage: GPUTextureUsage.RENDER_ATTACHMENT,
        });

        gpuStateRef.current = {
          adapter,
          device,
          context,
          format,
          pipeline,
          depthTexture,
          vertexBuffer: null,
          indexBuffer: null,
          uniformBuffer,
          bindGroup,
          indexCount: 0,
        };

        log('WebGPU initialized successfully!');
        setIsReady(true);
        onReady?.();
      } catch (err) {
        const errMsg = err instanceof Error ? err.message : 'WebGPU initialization failed';
        log(`ERROR: WebGPU init failed: ${errMsg}`);
        setError(errMsg);
        reportError(errMsg);
      }
    };

    // Use ResizeObserver to wait for container to have non-zero size
    resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const { width, height } = entry.contentRect;
        initWebGPU(width, height);
      }
    });
    resizeObserver.observe(container);

    // Also try immediately in case container already has size
    const rect = container.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      initWebGPU(rect.width, rect.height);
    }

    return () => {
      cancelled = true;
      if (resizeObserver) {
        resizeObserver.disconnect();
      }
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
      // Note: Don't destroy device here - StrictMode causes double mount
      // Device cleanup happens when component truly unmounts
    };
  }, [onReady, wireframe]);

  // Cleanup on unmount only - but don't destroy if device already lost
  useEffect(() => {
    return () => {
      const gpu = gpuStateRef.current;
      if (gpu) {
        // Only destroy if device is still valid
        try {
          gpu.device.destroy();
        } catch {
          // Device already lost, ignore
        }
        gpuStateRef.current = null;
      }
    };
  }, []);

  // Update mesh data - must run after WebGPU is ready
  useEffect(() => {
    const gpu = gpuStateRef.current;
    // Use console.log instead of log() to avoid re-render loop
    console.log(`[Viewport] Mesh effect - gpu:${!!gpu} nodes:${!!nodes} elements:${!!elements} scalars:${!!scalars} isReady:${isReady}`);
    if (!gpu) {
      return;
    }
    if (!nodes || !elements) {
      return;
    }

    // CRITICAL: Validate incoming nodes data BEFORE any processing
    // This helps diagnose whether corruption happens in data transfer or rendering
    let nodesMinVal = Infinity, nodesMaxVal = -Infinity;
    let nodesNanCount = 0, nodesInfCount = 0;
    for (let i = 0; i < nodes.length; i++) {
      const v = nodes[i];
      if (Number.isNaN(v)) nodesNanCount++;
      else if (!Number.isFinite(v)) nodesInfCount++;
      else {
        if (v < nodesMinVal) nodesMinVal = v;
        if (v > nodesMaxVal) nodesMaxVal = v;
      }
    }

    // Check for data corruption: very large values, NaN, or Inf
    const isCorrupted = nodesNanCount > 0 || nodesInfCount > 0 ||
                        nodesMinVal < -10000 || nodesMaxVal > 10000;

    if (isCorrupted) {
      console.error(`[Viewport] CORRUPTED NODES DATA DETECTED!`,
        `len=${nodes.length}, range=[${nodesMinVal.toFixed(2)}, ${nodesMaxVal.toFixed(2)}]`,
        `NaN=${nodesNanCount}, Inf=${nodesInfCount}`,
        `node0=(${nodes[0]}, ${nodes[1]}, ${nodes[2]})`);
    }

    // Check if mesh data actually changed (avoid duplicate updates)
    // Note: We always regenerate vertex data when nodes change because
    // during animation, node positions change even if the array length stays the same.
    // The optimization to skip regeneration is only safe for element topology changes,
    // not position updates.

    console.log(`[Viewport] Updating mesh: ${nodes.length / 3} nodes, ${elements.length / 3} triangles, nodeRange=[${nodesMinVal.toFixed(2)}, ${nodesMaxVal.toFixed(2)}]`);

    // Generate vertex data with normals and colors
    const vertexData = generateVertexData(nodes, elements, partIds, scalars, contourRange);
    const bufferSize = vertexData.byteLength;

    console.log(`[Viewport] Vertex data generated: ${vertexData.length / 10} vertices, ${bufferSize} bytes`);

    // Check device limits
    const maxBufferSize = gpu.device.limits.maxBufferSize;
    if (bufferSize > maxBufferSize) {
      console.error(`[Viewport] Buffer size ${bufferSize} exceeds device limit ${maxBufferSize}`);
      return;
    }

    // Reuse buffer if same size, otherwise create new
    if (gpu.vertexBuffer && gpu.vertexBuffer.size === bufferSize) {
      // Reuse existing buffer
    } else {
      // Destroy old buffer first
      if (gpu.vertexBuffer) {
        gpu.vertexBuffer.destroy();
      }
      gpu.vertexBuffer = gpu.device.createBuffer({
        size: bufferSize,
        usage: GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST,
      });
    }

    // Write data to buffer
    // NOTE: Pass the buffer with explicit offset and size to ensure correct data transfer
    gpu.device.queue.writeBuffer(gpu.vertexBuffer, 0, vertexData.buffer, vertexData.byteOffset, vertexData.byteLength);

    // Update index count (3 vertices per triangle, no index buffer for now)
    gpu.indexCount = bufferSize / 40; // 40 bytes per vertex
    console.log(`[Viewport] Mesh buffer ready, indexCount: ${gpu.indexCount}`);
  }, [nodes, elements, partIds, scalars, contourRange, isReady]);

  // Update background color ref when prop changes
  backgroundColorRef.current = backgroundColor;

  // On-demand render function - called when state changes, not in a loop
  const renderOnce = useCallback(() => {
    const gpu = gpuStateRef.current;
    const canvas = canvasRef.current;
    if (!gpu || !canvas || deviceLostRef.current) return;

    // Skip rendering if canvas has zero size
    if (canvas.width === 0 || canvas.height === 0) return;

    const frameCount = frameCountRef.current++;

    // Log first few frames
    if (frameCount < 5) {
      console.log(`[Viewport] Render frame ${frameCount}: ${canvas.width}x${canvas.height}`);
    }

    try {
      const bg = backgroundColorRef.current;

      // Get current texture
      const currentTexture = gpu.context.getCurrentTexture();

      // Update uniforms
      const uniformData = createUniformData(
        cameraRef.current,
        canvas.width,
        canvas.height,
        bg
      );
      gpu.device.queue.writeBuffer(gpu.uniformBuffer, 0, new Float32Array(uniformData));

      // Create command encoder
      const commandEncoder = gpu.device.createCommandEncoder();

      // Begin render pass
      const renderPass = commandEncoder.beginRenderPass({
        colorAttachments: [
          {
            view: currentTexture.createView(),
            clearValue: { r: bg[0], g: bg[1], b: bg[2], a: bg[3] },
            loadOp: 'clear',
            storeOp: 'store',
          },
        ],
        depthStencilAttachment: {
          view: gpu.depthTexture.createView(),
          depthClearValue: 1.0,
          depthLoadOp: 'clear',
          depthStoreOp: 'store',
        },
      });

      renderPass.setPipeline(gpu.pipeline);
      renderPass.setBindGroup(0, gpu.bindGroup);

      if (gpu.vertexBuffer && gpu.indexCount > 0) {
        renderPass.setVertexBuffer(0, gpu.vertexBuffer);
        renderPass.draw(gpu.indexCount);
        if (frameCount < 5) {
          console.log(`[Viewport] DRAW: ${gpu.indexCount} vertices`);
        }
      }

      renderPass.end();
      gpu.device.queue.submit([commandEncoder.finish()]);

      if (frameCount < 5) {
        console.log(`[Viewport] Frame ${frameCount} submitted`);
      }
    } catch (err) {
      console.error('[Viewport] Render error:', err);
      // If error is due to device loss, mark it
      if (String(err).includes('lost') || String(err).includes('destroyed')) {
        deviceLostRef.current = true;
      }
    }
  }, []);

  // Render when GPU is ready and mesh is loaded
  useEffect(() => {
    if (!isReady || !gpuStateRef.current) return;

    console.log('[Viewport] GPU ready, scheduling initial render');
    // Schedule render on next animation frame
    const rafId = requestAnimationFrame(() => {
      renderOnce();
    });

    return () => cancelAnimationFrame(rafId);
  }, [isReady, renderOnce]);

  // Re-render when mesh data or contour data changes
  useEffect(() => {
    if (!isReady || !gpuStateRef.current?.vertexBuffer) return;

    console.log('[Viewport] Mesh changed, scheduling render');
    const rafId = requestAnimationFrame(() => {
      renderOnce();
    });

    return () => cancelAnimationFrame(rafId);
  }, [isReady, nodes, elements, scalars, contourRange, renderOnce]);

  // Handle resize
  useEffect(() => {
    const container = containerRef.current;
    const canvas = canvasRef.current;
    if (!container || !canvas) return;

    const resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const { width, height } = entry.contentRect;
        // Skip if dimensions are zero
        if (width === 0 || height === 0) continue;

        const dpr = window.devicePixelRatio || 1;
        const newWidth = Math.max(1, Math.floor(width * dpr));
        const newHeight = Math.max(1, Math.floor(height * dpr));

        canvas.width = newWidth;
        canvas.height = newHeight;

        // Recreate depth texture
        const gpu = gpuStateRef.current;
        if (gpu) {
          gpu.depthTexture.destroy();
          gpu.depthTexture = gpu.device.createTexture({
            size: [newWidth, newHeight],
            format: 'depth24plus',
            usage: GPUTextureUsage.RENDER_ATTACHMENT,
          });
          // Re-render after resize
          requestAnimationFrame(() => renderOnce());
        }
      }
    });

    resizeObserver.observe(container);
    return () => resizeObserver.disconnect();
  }, [renderOnce]);

  // Mouse event handlers
  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    mouseRef.current = {
      isDown: true,
      button: e.button,
      lastX: e.clientX,
      lastY: e.clientY,
    };
  }, []);

  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    const mouse = mouseRef.current;
    if (!mouse.isDown) return;

    const dx = e.clientX - mouse.lastX;
    const dy = e.clientY - mouse.lastY;
    mouse.lastX = e.clientX;
    mouse.lastY = e.clientY;

    const camera = cameraRef.current;
    const sensitivity = 0.005;

    if (mouse.button === 0) {
      // Left button: orbit
      orbitCamera(camera, dx * sensitivity, dy * sensitivity);
    } else if (mouse.button === 1 || mouse.button === 2) {
      // Middle/Right button: pan
      panCamera(camera, dx * sensitivity, dy * sensitivity);
    }

    onCameraChange?.(camera);
    // Trigger re-render on camera change
    requestAnimationFrame(() => renderOnce());
  }, [onCameraChange, renderOnce]);

  const handleMouseUp = useCallback(() => {
    mouseRef.current.isDown = false;
  }, []);

  // Handle wheel event with non-passive listener
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const handleWheel = (e: WheelEvent) => {
      e.preventDefault();
      const camera = cameraRef.current;
      const zoomFactor = e.deltaY > 0 ? 1.1 : 0.9;
      zoomCamera(camera, zoomFactor);
      onCameraChange?.(camera);
      // Trigger re-render on zoom
      requestAnimationFrame(() => renderOnce());
    };

    canvas.addEventListener('wheel', handleWheel, { passive: false });
    return () => canvas.removeEventListener('wheel', handleWheel);
  }, [onCameraChange, renderOnce]);

  const handleClick = useCallback((e: React.MouseEvent) => {
    if (!onPick) return;

    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    const y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    // TODO: Implement ray casting for picking
    // For now, just call with null
    onPick(null);
  }, [onPick]);

  // Expose methods via ref
  useImperativeHandle(ref, () => ({
    fitAll: () => {
      if (!nodes) {
        console.warn('[Viewport] fitAll called but no nodes available');
        return;
      }
      const bounds = computeBounds(nodes);
      console.log('[Viewport] fitAll bounds:', JSON.stringify(bounds));
      fitCameraToBounds(cameraRef.current, bounds);
      console.log('[Viewport] Camera after fitAll:', JSON.stringify(cameraRef.current));
      onCameraChange?.(cameraRef.current);
      // Trigger re-render after fitAll
      requestAnimationFrame(() => renderOnce());
    },
    setView: (view: StandardView) => {
      setStandardView(cameraRef.current, view);
      onCameraChange?.(cameraRef.current);
      requestAnimationFrame(() => renderOnce());
    },
    getCamera: () => ({ ...cameraRef.current }),
    setCamera: (state: CameraState) => {
      cameraRef.current = { ...state };
      onCameraChange?.(cameraRef.current);
      requestAnimationFrame(() => renderOnce());
    },
    screenshot: async (format = 'png') => {
      const canvas = canvasRef.current;
      if (!canvas) throw new Error('Canvas not available');

      return new Promise((resolve, reject) => {
        canvas.toBlob(
          (blob) => {
            if (blob) resolve(blob);
            else reject(new Error('Failed to create screenshot'));
          },
          `image/${format}`
        );
      });
    },
    getContext: () => gpuStateRef.current?.context ?? null,
  }), [nodes, onCameraChange, renderOnce]);

  if (error) {
    return (
      <div
        ref={containerRef}
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          backgroundColor: '#1a1a1a',
          color: '#ff4444',
        }}
      >
        <div style={{ textAlign: 'center' }}>
          <div style={{ fontWeight: 'bold', marginBottom: '0.5rem' }}>WebGPU Error</div>
          <div style={{ fontSize: '0.875rem' }}>{error}</div>
        </div>
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      style={{ width: '100%', height: '100%', position: 'relative', overflow: 'hidden' }}
    >
      <canvas
        id={canvasIdRef.current}
        ref={canvasRef}
        style={{
          width: '100%',
          height: '100%',
          display: 'block',
          position: 'absolute',
          top: 0,
          left: 0,
        }}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        onClick={handleClick}
        onContextMenu={(e) => e.preventDefault()}
      />
      {/* WebGPU initialization status overlay */}
      {!isReady && (
        <div
          style={{
            position: 'absolute',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            backgroundColor: 'rgba(0, 0, 0, 0.8)',
            color: '#fff',
            fontSize: '14px',
          }}
        >
          <div style={{ textAlign: 'center' }}>
            <div style={{ marginBottom: '8px' }}>Initializing WebGPU...</div>
            <div style={{ fontSize: '12px', color: '#888' }}>
              If this persists, check browser WebGPU support
            </div>
          </div>
        </div>
      )}
    </div>
  );
});

// WGSL Shader
const MESH_SHADER = `
struct Uniforms {
  mvp: mat4x4<f32>,
  model: mat4x4<f32>,
  lightDir: vec3<f32>,
  _pad1: f32,
  ambient: f32,
  diffuse: f32,
  specular: f32,
  shininess: f32,
}

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexInput {
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) color: vec4<f32>,
}

struct VertexOutput {
  @builtin(position) position: vec4<f32>,
  @location(0) worldNormal: vec3<f32>,
  @location(1) color: vec4<f32>,
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
  var output: VertexOutput;
  output.position = uniforms.mvp * vec4<f32>(input.position, 1.0);
  output.worldNormal = (uniforms.model * vec4<f32>(input.normal, 0.0)).xyz;
  output.color = input.color;
  return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
  // Simple directional lighting
  let N = normalize(input.worldNormal);
  let L = normalize(uniforms.lightDir);

  let NdotL = max(dot(N, L), 0.0);
  let diffuse = uniforms.diffuse * NdotL;
  let ambient = uniforms.ambient;

  let lighting = ambient + diffuse;
  return vec4<f32>(input.color.rgb * lighting, input.color.a);
}
`;

// Helper functions
function generateVertexData(
  nodes: Float32Array,
  elements: Uint32Array,
  partIds?: Uint32Array,
  scalars?: Float32Array,
  contourRange?: [number, number]
): Float32Array {
  // Each element has 3 vertices, each vertex has 10 floats (pos3 + normal3 + color4)
  const triangleCount = elements.length / 3;
  const vertexData = new Float32Array(triangleCount * 3 * 10);

  // Debug first few triangles
  const maxNodeIdx = nodes.length / 3;

  // Check node data range
  let minNode = Infinity, maxNode = -Infinity;
  let nodeNanCount = 0, nodeInfCount = 0;
  for (let i = 0; i < nodes.length; i++) {
    const v = nodes[i];
    if (isNaN(v)) nodeNanCount++;
    else if (!isFinite(v)) nodeInfCount++;
    else {
      if (v < minNode) minNode = v;
      if (v > maxNode) maxNode = v;
    }
  }
  console.log('[generateVertexData] triangleCount:', triangleCount, 'maxNodeIdx:', maxNodeIdx,
    'nodeRange:', [minNode.toFixed(2), maxNode.toFixed(2)],
    'NaN:', nodeNanCount, 'Inf:', nodeInfCount);

  // Check for out-of-bounds indices - check ALL triangles
  let outOfBounds = 0;
  let maxElementIdx = 0;
  for (let i = 0; i < triangleCount; i++) {
    const i0 = elements[i * 3];
    const i1 = elements[i * 3 + 1];
    const i2 = elements[i * 3 + 2];
    maxElementIdx = Math.max(maxElementIdx, i0, i1, i2);
    if (i0 >= maxNodeIdx || i1 >= maxNodeIdx || i2 >= maxNodeIdx) {
      outOfBounds++;
      if (outOfBounds <= 5) {
        console.warn('[generateVertexData] Triangle', i, 'has out-of-bounds index:', { i0, i1, i2, maxNodeIdx });
      }
    } else if (i < 3) {
      const p0 = [nodes[i0 * 3], nodes[i0 * 3 + 1], nodes[i0 * 3 + 2]];
      const p1 = [nodes[i1 * 3], nodes[i1 * 3 + 1], nodes[i1 * 3 + 2]];
      const p2 = [nodes[i2 * 3], nodes[i2 * 3 + 1], nodes[i2 * 3 + 2]];
      console.log('[generateVertexData] Triangle', i, ':', {
        indices: [i0, i1, i2],
        p0, p1, p2
      });
    }
  }
  console.log('[generateVertexData] maxElementIdx:', maxElementIdx, 'maxNodeIdx:', maxNodeIdx);
  if (outOfBounds > 0) {
    console.error('[generateVertexData] Found', outOfBounds, 'out-of-bounds indices in', triangleCount, 'triangles!');
  }

  const colors = [
    [0.8, 0.2, 0.2, 1.0], // Red
    [0.2, 0.8, 0.2, 1.0], // Green
    [0.2, 0.2, 0.8, 1.0], // Blue
    [0.8, 0.8, 0.2, 1.0], // Yellow
    [0.8, 0.2, 0.8, 1.0], // Magenta
    [0.2, 0.8, 0.8, 1.0], // Cyan
    [0.8, 0.5, 0.2, 1.0], // Orange
    [0.5, 0.2, 0.8, 1.0], // Purple
    [0.2, 0.5, 0.8, 1.0], // Sky blue
    [0.5, 0.8, 0.2, 1.0], // Lime
  ];

  for (let i = 0; i < triangleCount; i++) {
    const i0 = elements[i * 3];
    const i1 = elements[i * 3 + 1];
    const i2 = elements[i * 3 + 2];

    // Get positions
    const p0 = [nodes[i0 * 3], nodes[i0 * 3 + 1], nodes[i0 * 3 + 2]];
    const p1 = [nodes[i1 * 3], nodes[i1 * 3 + 1], nodes[i1 * 3 + 2]];
    const p2 = [nodes[i2 * 3], nodes[i2 * 3 + 1], nodes[i2 * 3 + 2]];

    // Calculate normal
    const e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    const e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    const normal = normalize([
      e1[1] * e2[2] - e1[2] * e2[1],
      e1[2] * e2[0] - e1[0] * e2[2],
      e1[0] * e2[1] - e1[1] * e2[0],
    ]);

    // Get color (by part or contour)
    let color: number[];
    if (scalars && contourRange && scalars.length > 0) {
      // Use contour color - scalars are node-based, so use node indices
      // Ensure we don't access out-of-bounds
      const s0 = i0 < scalars.length ? scalars[i0] : 0;
      const s1 = i1 < scalars.length ? scalars[i1] : 0;
      const s2 = i2 < scalars.length ? scalars[i2] : 0;
      const scalar = (s0 + s1 + s2) / 3;

      // Debug: log first triangle's scalar values
      if (i === 0) {
        console.log(`[generateVertexData] Contour: scalars.len=${scalars.length}, range=[${contourRange[0].toExponential(2)}, ${contourRange[1].toExponential(2)}], s0=${s0.toExponential(2)}, s1=${s1.toExponential(2)}, s2=${s2.toExponential(2)}, avg=${scalar.toExponential(2)}`);
      }

      color = scalarToColor(scalar, contourRange[0], contourRange[1]);
    } else if (partIds) {
      color = colors[partIds[i] % colors.length];
    } else {
      color = [0.7, 0.7, 0.7, 1.0];
    }

    // Write vertex data for all 3 vertices
    for (let v = 0; v < 3; v++) {
      const pos = [p0, p1, p2][v];
      const offset = (i * 3 + v) * 10;

      vertexData[offset + 0] = pos[0];
      vertexData[offset + 1] = pos[1];
      vertexData[offset + 2] = pos[2];
      vertexData[offset + 3] = normal[0];
      vertexData[offset + 4] = normal[1];
      vertexData[offset + 5] = normal[2];
      vertexData[offset + 6] = color[0];
      vertexData[offset + 7] = color[1];
      vertexData[offset + 8] = color[2];
      vertexData[offset + 9] = color[3];
    }
  }

  // Log first 3 vertices
  console.log('[generateVertexData] First 3 vertices:');
  for (let i = 0; i < 3; i++) {
    const offset = i * 10;
    console.log(`  v${i}: pos=(${vertexData[offset].toFixed(2)}, ${vertexData[offset+1].toFixed(2)}, ${vertexData[offset+2].toFixed(2)}), color=(${vertexData[offset+6].toFixed(2)}, ${vertexData[offset+7].toFixed(2)}, ${vertexData[offset+8].toFixed(2)})`);
  }

  return vertexData;
}

function normalize(v: number[]): [number, number, number] {
  const len = Math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
  if (len === 0) return [0, 0, 1];
  return [v[0] / len, v[1] / len, v[2] / len];
}

function scalarToColor(value: number, min: number, max: number): number[] {
  // Handle NaN, Inf, and edge cases
  if (!Number.isFinite(value) || !Number.isFinite(min) || !Number.isFinite(max)) {
    return [0.5, 0.5, 0.5, 1.0]; // Gray for invalid values
  }

  // Handle zero range
  const range = max - min;
  if (range <= 0) {
    return [0.0, 0.0, 1.0, 1.0]; // Blue for zero range
  }

  // Normalize value to [0, 1]
  const t = Math.max(0, Math.min(1, (value - min) / range));

  // Jet colormap approximation (blue -> cyan -> green -> yellow -> red)
  const r = Math.min(1, Math.max(0, 1.5 - Math.abs(4 * t - 3)));
  const g = Math.min(1, Math.max(0, 1.5 - Math.abs(4 * t - 2)));
  const b = Math.min(1, Math.max(0, 1.5 - Math.abs(4 * t - 1)));
  return [r, g, b, 1.0];
}

function createUniformData(
  camera: CameraState,
  width: number,
  height: number,
  _backgroundColor: number[]
): Float32Array {
  const data = new Float32Array(64); // 256 bytes / 4

  // MVP matrix
  const mvp = computeMVP(camera, width / height);
  data.set(mvp, 0);

  // Model matrix (identity for now)
  data.set([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1], 16);

  // Light direction
  data[32] = 0.5;
  data[33] = 0.7;
  data[34] = 1.0;
  data[35] = 0; // padding

  // Lighting params
  data[36] = 0.3; // ambient
  data[37] = 0.7; // diffuse
  data[38] = 0.3; // specular
  data[39] = 32; // shininess

  return data;
}

let mvpLogCount = 0;
function computeMVP(camera: CameraState, aspect: number): Float32Array {
  // View matrix (lookAt)
  const view = lookAt(camera.position, camera.target, camera.up);

  // Projection matrix (perspective)
  const proj = perspective(
    (camera.fov * Math.PI) / 180,
    aspect,
    camera.near,
    camera.far
  );

  // MVP = proj * view
  const mvp = multiplyMatrices(proj, view);

  if (mvpLogCount < 2) {
    console.log('[MVP] aspect:', aspect, 'near:', camera.near, 'far:', camera.far);
    console.log('[MVP] view:', Array.from(view).map(v => v.toFixed(3)).join(', '));
    console.log('[MVP] proj:', Array.from(proj).map(v => v.toFixed(3)).join(', '));
    console.log('[MVP] mvp:', Array.from(mvp).map(v => v.toFixed(3)).join(', '));
    mvpLogCount++;
  }

  return mvp;
}

function lookAt(
  eye: [number, number, number],
  target: [number, number, number],
  up: [number, number, number]
): Float32Array {
  const z = normalize([
    eye[0] - target[0],
    eye[1] - target[1],
    eye[2] - target[2],
  ]);
  const x = normalize(cross(up, z as [number, number, number]));
  const y = cross(z as [number, number, number], x as [number, number, number]);

  return new Float32Array([
    x[0], y[0], z[0], 0,
    x[1], y[1], z[1], 0,
    x[2], y[2], z[2], 0,
    -dot(x, eye), -dot(y, eye), -dot(z, eye), 1,
  ]);
}

function perspective(
  fov: number,
  aspect: number,
  near: number,
  far: number
): Float32Array {
  const f = 1 / Math.tan(fov / 2);
  const nf = 1 / (near - far);

  return new Float32Array([
    f / aspect, 0, 0, 0,
    0, f, 0, 0,
    0, 0, (far + near) * nf, -1,
    0, 0, 2 * far * near * nf, 0,
  ]);
}

function multiplyMatrices(a: Float32Array, b: Float32Array): Float32Array {
  const result = new Float32Array(16);
  for (let i = 0; i < 4; i++) {
    for (let j = 0; j < 4; j++) {
      let sum = 0;
      for (let k = 0; k < 4; k++) {
        sum += a[i + k * 4] * b[k + j * 4];
      }
      result[i + j * 4] = sum;
    }
  }
  return result;
}

function cross(a: number[], b: [number, number, number]): [number, number, number] {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ];
}

function dot(a: number[], b: [number, number, number]): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

function computeBounds(nodes: Float32Array): { min: number[]; max: number[] } {
  const min = [Infinity, Infinity, Infinity];
  const max = [-Infinity, -Infinity, -Infinity];

  for (let i = 0; i < nodes.length; i += 3) {
    min[0] = Math.min(min[0], nodes[i]);
    min[1] = Math.min(min[1], nodes[i + 1]);
    min[2] = Math.min(min[2], nodes[i + 2]);
    max[0] = Math.max(max[0], nodes[i]);
    max[1] = Math.max(max[1], nodes[i + 1]);
    max[2] = Math.max(max[2], nodes[i + 2]);
  }

  return { min, max };
}

function fitCameraToBounds(
  camera: CameraState,
  bounds: { min: number[]; max: number[] }
) {
  const center = [
    (bounds.min[0] + bounds.max[0]) / 2,
    (bounds.min[1] + bounds.max[1]) / 2,
    (bounds.min[2] + bounds.max[2]) / 2,
  ];

  const size = Math.max(
    bounds.max[0] - bounds.min[0],
    bounds.max[1] - bounds.min[1],
    bounds.max[2] - bounds.min[2]
  );

  const distance = size / (2 * Math.tan((camera.fov * Math.PI) / 360));

  camera.target = center as [number, number, number];
  camera.position = [
    center[0],
    center[1],
    center[2] + distance * 1.5,
  ];
  camera.near = distance * 0.01;
  camera.far = distance * 100;
}

function setStandardView(camera: CameraState, view: StandardView) {
  const distance = Math.sqrt(
    Math.pow(camera.position[0] - camera.target[0], 2) +
    Math.pow(camera.position[1] - camera.target[1], 2) +
    Math.pow(camera.position[2] - camera.target[2], 2)
  );

  const t = camera.target;
  camera.up = [0, 1, 0];

  switch (view) {
    case 'front':
      camera.position = [t[0], t[1], t[2] + distance];
      break;
    case 'back':
      camera.position = [t[0], t[1], t[2] - distance];
      break;
    case 'left':
      camera.position = [t[0] - distance, t[1], t[2]];
      break;
    case 'right':
      camera.position = [t[0] + distance, t[1], t[2]];
      break;
    case 'top':
      camera.position = [t[0], t[1] + distance, t[2]];
      camera.up = [0, 0, -1];
      break;
    case 'bottom':
      camera.position = [t[0], t[1] - distance, t[2]];
      camera.up = [0, 0, 1];
      break;
    case 'isometric':
      const d = distance / Math.sqrt(3);
      camera.position = [t[0] + d, t[1] + d, t[2] + d];
      break;
  }
}

function orbitCamera(camera: CameraState, dx: number, dy: number) {
  const pos = camera.position;
  const target = camera.target;

  // Vector from target to camera
  let x = pos[0] - target[0];
  let y = pos[1] - target[1];
  let z = pos[2] - target[2];

  // Convert to spherical
  const r = Math.sqrt(x * x + y * y + z * z);
  let theta = Math.atan2(x, z);
  let phi = Math.acos(Math.max(-1, Math.min(1, y / r)));

  // Apply rotation
  theta -= dx;
  phi = Math.max(0.01, Math.min(Math.PI - 0.01, phi + dy));

  // Convert back to cartesian
  camera.position = [
    target[0] + r * Math.sin(phi) * Math.sin(theta),
    target[1] + r * Math.cos(phi),
    target[2] + r * Math.sin(phi) * Math.cos(theta),
  ];
}

function panCamera(camera: CameraState, dx: number, dy: number) {
  // Calculate right and up vectors
  const forward = normalize([
    camera.target[0] - camera.position[0],
    camera.target[1] - camera.position[1],
    camera.target[2] - camera.position[2],
  ]);
  const right = normalize(cross(forward, camera.up));
  const up = cross(right, forward);

  // Scale pan by distance
  const dist = Math.sqrt(
    Math.pow(camera.position[0] - camera.target[0], 2) +
    Math.pow(camera.position[1] - camera.target[1], 2) +
    Math.pow(camera.position[2] - camera.target[2], 2)
  );
  const scale = dist * 0.5;

  // Apply pan
  const panX = right[0] * dx * scale + up[0] * dy * scale;
  const panY = right[1] * dx * scale + up[1] * dy * scale;
  const panZ = right[2] * dx * scale + up[2] * dy * scale;

  camera.position[0] -= panX;
  camera.position[1] -= panY;
  camera.position[2] -= panZ;
  camera.target[0] -= panX;
  camera.target[1] -= panY;
  camera.target[2] -= panZ;
}

function zoomCamera(camera: CameraState, factor: number) {
  const pos = camera.position;
  const target = camera.target;

  // Vector from target to camera
  const dx = pos[0] - target[0];
  const dy = pos[1] - target[1];
  const dz = pos[2] - target[2];

  // Scale distance
  camera.position = [
    target[0] + dx * factor,
    target[1] + dy * factor,
    target[2] + dz * factor,
  ];
}

export default Viewport;
