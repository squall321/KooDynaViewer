let wasm;

let cachedUint8ArrayMemory0 = null;

function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });

cachedTextDecoder.decode();

const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(ptr, len);
}

let heap = new Array(128).fill(undefined);

heap.push(undefined, null, true, false);

function getObject(idx) { return heap[idx]; }

let heap_next = heap.length;

function addHeapObject(obj) {
    if (heap_next === heap.length) heap.push(heap.length + 1);
    const idx = heap_next;
    heap_next = heap[idx];

    heap[idx] = obj;
    return idx;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedFloat32ArrayMemory0 = null;

function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let cachedFloat64ArrayMemory0 = null;

function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

let cachedUint32ArrayMemory0 = null;

function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.byteLength === 0) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let WASM_VECTOR_LEN = 0;

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    }
}

function passStringToWasm0(arg, malloc, realloc) {

    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }

    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let cachedDataViewMemory0 = null;

function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function dropObject(idx) {
    if (idx < 132) return;
    heap[idx] = heap_next;
    heap_next = idx;
}

function takeObject(idx) {
    const ret = getObject(idx);
    dropObject(idx);
    return ret;
}
/**
 * Initialize the WASM module (call once at startup)
 */
export function init() {
    wasm.init();
}

/**
 * Get the library version
 * @returns {string}
 */
export function version() {
    let deferred1_0;
    let deferred1_1;
    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
        wasm.version(retptr);
        var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
        var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
        deferred1_0 = r0;
        deferred1_1 = r1;
        return getStringFromWasm0(r0, r1);
    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArrayJsValueToWasm0(array, malloc) {
    const ptr = malloc(array.length * 4, 4) >>> 0;
    const mem = getDataViewMemory0();
    for (let i = 0; i < array.length; i++) {
        mem.setUint32(ptr + 4 * i, addHeapObject(array[i]), true);
    }
    WASM_VECTOR_LEN = array.length;
    return ptr;
}

function getArrayJsValueFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(takeObject(mem.getUint32(i, true)));
    }
    return result;
}

function passArrayF32ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 4, 4) >>> 0;
    getFloat32ArrayMemory0().set(arg, ptr / 4);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

const AnimationControllerWasmFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_animationcontrollerwasm_free(ptr >>> 0, 1));
/**
 * Animation controller for JavaScript
 */
export class AnimationControllerWasm {

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        AnimationControllerWasmFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_animationcontrollerwasm_free(ptr, 0);
    }
    /**
     * @param {number} frame_count
     */
    constructor(frame_count) {
        const ret = wasm.animationcontrollerwasm_new(frame_count);
        this.__wbg_ptr = ret >>> 0;
        AnimationControllerWasmFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    play() {
        wasm.animationcontrollerwasm_play(this.__wbg_ptr);
    }
    pause() {
        wasm.animationcontrollerwasm_pause(this.__wbg_ptr);
    }
    stop() {
        wasm.animationcontrollerwasm_stop(this.__wbg_ptr);
    }
    next_frame() {
        wasm.animationcontrollerwasm_next_frame(this.__wbg_ptr);
    }
    prev_frame() {
        wasm.animationcontrollerwasm_prev_frame(this.__wbg_ptr);
    }
    /**
     * @param {number} frame
     */
    set_frame(frame) {
        wasm.animationcontrollerwasm_set_frame(this.__wbg_ptr, frame);
    }
    /**
     * @returns {number}
     */
    get current_frame() {
        const ret = wasm.animationcontrollerwasm_current_frame(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get frame_count() {
        const ret = wasm.animationcontrollerwasm_frame_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get fps() {
        const ret = wasm.animationcontrollerwasm_fps(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} fps
     */
    set fps(fps) {
        wasm.animationcontrollerwasm_set_fps(this.__wbg_ptr, fps);
    }
    /**
     * @returns {boolean}
     */
    get is_playing() {
        const ret = wasm.animationcontrollerwasm_is_playing(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    get loop_enabled() {
        const ret = wasm.animationcontrollerwasm_loop_enabled(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {boolean} enabled
     */
    set loop_enabled(enabled) {
        wasm.animationcontrollerwasm_set_loop_enabled(this.__wbg_ptr, enabled);
    }
    /**
     * Get normalized position [0, 1]
     * @returns {number}
     */
    normalized_position() {
        const ret = wasm.animationcontrollerwasm_normalized_position(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) AnimationControllerWasm.prototype[Symbol.dispose] = AnimationControllerWasm.prototype.free;

const BoundingBoxFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_boundingbox_free(ptr >>> 0, 1));
/**
 * Bounding box information
 */
export class BoundingBox {

    static __wrap(ptr) {
        ptr = ptr >>> 0;
        const obj = Object.create(BoundingBox.prototype);
        obj.__wbg_ptr = ptr;
        BoundingBoxFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        BoundingBoxFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_boundingbox_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get min_x() {
        const ret = wasm.boundingbox_min_x(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get min_y() {
        const ret = wasm.boundingbox_min_y(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get min_z() {
        const ret = wasm.animationcontrollerwasm_fps(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get max_x() {
        const ret = wasm.boundingbox_max_x(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get max_y() {
        const ret = wasm.boundingbox_max_y(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get max_z() {
        const ret = wasm.boundingbox_max_z(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the center of the bounding box
     * @returns {Float32Array}
     */
    center() {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            wasm.boundingbox_center(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var v1 = getArrayF32FromWasm0(r0, r1).slice();
            wasm.__wbindgen_free(r0, r1 * 4, 4);
            return v1;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Get the size of the bounding box
     * @returns {Float32Array}
     */
    size() {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            wasm.boundingbox_size(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var v1 = getArrayF32FromWasm0(r0, r1).slice();
            wasm.__wbindgen_free(r0, r1 * 4, 4);
            return v1;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Get the diagonal length
     * @returns {number}
     */
    diagonal() {
        const ret = wasm.boundingbox_diagonal(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) BoundingBox.prototype[Symbol.dispose] = BoundingBox.prototype.free;

const D3plotReaderWasmFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_d3plotreaderwasm_free(ptr >>> 0, 1));
/**
 * D3plot reader exposed to JavaScript
 */
export class D3plotReaderWasm {

    static __wrap(ptr) {
        ptr = ptr >>> 0;
        const obj = Object.create(D3plotReaderWasm.prototype);
        obj.__wbg_ptr = ptr;
        D3plotReaderWasmFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        D3plotReaderWasmFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_d3plotreaderwasm_free(ptr, 0);
    }
    /**
     * Create a reader from an ArrayBuffer
     * @param {Uint8Array} data
     */
    constructor(data) {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            const ptr0 = passArray8ToWasm0(data, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            wasm.d3plotreaderwasm_new(retptr, ptr0, len0);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
            if (r2) {
                throw takeObject(r1);
            }
            this.__wbg_ptr = r0 >>> 0;
            D3plotReaderWasmFinalization.register(this, this.__wbg_ptr, this);
            return this;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Create from multiple file buffers (for file families)
     *
     * buffers[0] = base file (d3plot)
     * buffers[1..] = continuation files (d3plot01, d3plot02, ...)
     * @param {Uint8Array[]} buffers
     * @returns {D3plotReaderWasm}
     */
    static from_buffers(buffers) {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            const ptr0 = passArrayJsValueToWasm0(buffers, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            wasm.d3plotreaderwasm_from_buffers(retptr, ptr0, len0);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
            if (r2) {
                throw takeObject(r1);
            }
            return D3plotReaderWasm.__wrap(r0);
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Get mesh information
     * @returns {MeshInfo}
     */
    get_mesh_info() {
        const ret = wasm.d3plotreaderwasm_get_mesh_info(this.__wbg_ptr);
        return MeshInfo.__wrap(ret);
    }
    /**
     * Get bounding box
     * @returns {BoundingBox | undefined}
     */
    get_bounding_box() {
        const ret = wasm.d3plotreaderwasm_get_bounding_box(this.__wbg_ptr);
        return ret === 0 ? undefined : BoundingBox.__wrap(ret);
    }
    /**
     * Get node coordinates as Float32Array [x0, y0, z0, x1, y1, z1, ...]
     * IMPORTANT: Uses copy_from to copy data to JS heap, avoiding WASM memory view issues
     * @returns {Float32Array}
     */
    get_nodes() {
        const ret = wasm.d3plotreaderwasm_get_nodes(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get node IDs as Uint32Array
     * @returns {Uint32Array}
     */
    get_node_ids() {
        const ret = wasm.d3plotreaderwasm_get_node_ids(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get element connectivity as Uint32Array
     * Format: [elem_id, part_id, type, num_nodes, n0, n1, ..., elem_id, ...]
     * @returns {Uint32Array}
     */
    get_elements() {
        const ret = wasm.d3plotreaderwasm_get_elements(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get part information
     * @returns {PartInfo[]}
     */
    get_parts() {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            wasm.d3plotreaderwasm_get_parts(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var v1 = getArrayJsValueFromWasm0(r0, r1).slice();
            wasm.__wbindgen_free(r0, r1 * 4, 4);
            return v1;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Get part IDs
     * @returns {Uint32Array}
     */
    get_part_ids() {
        const ret = wasm.d3plotreaderwasm_get_part_ids(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get state count
     * @returns {number}
     */
    get_state_count() {
        const ret = wasm.d3plotreaderwasm_get_state_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Get state information
     * @param {number} state_index
     * @returns {StateInfo | undefined}
     */
    get_state_info(state_index) {
        const ret = wasm.d3plotreaderwasm_get_state_info(this.__wbg_ptr, state_index);
        return ret === 0 ? undefined : StateInfo.__wrap(ret);
    }
    /**
     * Get time value for a state
     * @param {number} state_index
     * @returns {number}
     */
    get_time(state_index) {
        const ret = wasm.d3plotreaderwasm_get_time(this.__wbg_ptr, state_index);
        return ret;
    }
    /**
     * Get all time values
     * @returns {Float64Array}
     */
    get_times() {
        const ret = wasm.d3plotreaderwasm_get_times(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get node displacements for a state [dx0, dy0, dz0, dx1, dy1, dz1, ...]
     * State data contains absolute coordinates (deformed positions).
     * This function computes actual displacements by subtracting initial positions.
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_displacements(state_index) {
        const ret = wasm.d3plotreaderwasm_get_displacements(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get node velocities for a state
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_velocities(state_index) {
        const ret = wasm.d3plotreaderwasm_get_velocities(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get node accelerations for a state
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_accelerations(state_index) {
        const ret = wasm.d3plotreaderwasm_get_accelerations(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get shell element data for a state (raw data)
     * The shell_data contains NV2D values per shell element
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_shell_data(state_index) {
        const ret = wasm.d3plotreaderwasm_get_shell_data(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get solid element data for a state (raw data)
     * The solid_data contains NV3D values per solid element
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_solid_data(state_index) {
        const ret = wasm.d3plotreaderwasm_get_solid_data(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get beam element data for a state (raw data)
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_beam_data(state_index) {
        const ret = wasm.d3plotreaderwasm_get_beam_data(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get deformed node positions for a state
     * Note: d3plot state data stores absolute coordinates (deformed positions), not displacements.
     * This is equivalent to IU=1 behavior in LS-DYNA - state data contains coordinates directly.
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_deformed_nodes(state_index) {
        const ret = wasm.d3plotreaderwasm_get_deformed_nodes(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Validate all state data and log any anomalies
     * Call this after loading to check data integrity
     */
    validate_all_states() {
        wasm.d3plotreaderwasm_validate_all_states(this.__wbg_ptr);
    }
    /**
     * Get displacement magnitude for a state
     * State data contains absolute coordinates (deformed positions).
     * Displacement = deformed_position - initial_position
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_displacement_magnitude(state_index) {
        const ret = wasm.d3plotreaderwasm_get_displacement_magnitude(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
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
     * @param {Float32Array} element_values
     * @returns {Float32Array}
     */
    get_smooth_node_scalars(element_values) {
        const ptr0 = passArrayF32ToWasm0(element_values, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.d3plotreaderwasm_get_smooth_node_scalars(this.__wbg_ptr, ptr0, len0);
        return takeObject(ret);
    }
    /**
     * Get smooth normals computed by averaging face normals at each node
     * @returns {Float32Array}
     */
    get_smooth_normals() {
        const ret = wasm.d3plotreaderwasm_get_smooth_normals(this.__wbg_ptr);
        return takeObject(ret);
    }
    /**
     * Get smoothed shell data at nodes (for smooth contour rendering)
     * This smooths raw shell element data to node values
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_smooth_shell_data(state_index) {
        const ret = wasm.d3plotreaderwasm_get_smooth_shell_data(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Get smoothed solid data at nodes
     * @param {number} state_index
     * @returns {Float32Array}
     */
    get_smooth_solid_data(state_index) {
        const ret = wasm.d3plotreaderwasm_get_smooth_solid_data(this.__wbg_ptr, state_index);
        return takeObject(ret);
    }
    /**
     * Export mesh to JSON format
     * @returns {string}
     */
    to_json() {
        let deferred2_0;
        let deferred2_1;
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            wasm.d3plotreaderwasm_to_json(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
            var r3 = getDataViewMemory0().getInt32(retptr + 4 * 3, true);
            var ptr1 = r0;
            var len1 = r1;
            if (r3) {
                ptr1 = 0; len1 = 0;
                throw takeObject(r2);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
}
if (Symbol.dispose) D3plotReaderWasm.prototype[Symbol.dispose] = D3plotReaderWasm.prototype.free;

const MeshInfoFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_meshinfo_free(ptr >>> 0, 1));
/**
 * Mesh information exposed to JavaScript
 */
export class MeshInfo {

    static __wrap(ptr) {
        ptr = ptr >>> 0;
        const obj = Object.create(MeshInfo.prototype);
        obj.__wbg_ptr = ptr;
        MeshInfoFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        MeshInfoFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_meshinfo_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get node_count() {
        const ret = wasm.animationcontrollerwasm_current_frame(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get element_count() {
        const ret = wasm.animationcontrollerwasm_frame_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get part_count() {
        const ret = wasm.meshinfo_part_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get solid_count() {
        const ret = wasm.meshinfo_solid_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get shell_count() {
        const ret = wasm.meshinfo_shell_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get beam_count() {
        const ret = wasm.meshinfo_beam_count(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) MeshInfo.prototype[Symbol.dispose] = MeshInfo.prototype.free;

const PartInfoFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_partinfo_free(ptr >>> 0, 1));
/**
 * Part information exposed to JavaScript
 */
export class PartInfo {

    static __wrap(ptr) {
        ptr = ptr >>> 0;
        const obj = Object.create(PartInfo.prototype);
        obj.__wbg_ptr = ptr;
        PartInfoFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PartInfoFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_partinfo_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get id() {
        const ret = wasm.meshinfo_solid_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {string | undefined}
     */
    get name() {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16);
            wasm.partinfo_name(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            let v1;
            if (r0 !== 0) {
                v1 = getStringFromWasm0(r0, r1).slice();
                wasm.__wbindgen_free(r0, r1 * 1, 1);
            }
            return v1;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * @returns {number}
     */
    get element_count() {
        const ret = wasm.meshinfo_shell_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get material_id() {
        const ret = wasm.meshinfo_beam_count(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) PartInfo.prototype[Symbol.dispose] = PartInfo.prototype.free;

const StateInfoFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_stateinfo_free(ptr >>> 0, 1));
/**
 * State information exposed to JavaScript
 */
export class StateInfo {

    static __wrap(ptr) {
        ptr = ptr >>> 0;
        const obj = Object.create(StateInfo.prototype);
        obj.__wbg_ptr = ptr;
        StateInfoFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        StateInfoFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_stateinfo_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get time() {
        const ret = wasm.stateinfo_time(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {boolean}
     */
    get has_displacement() {
        const ret = wasm.stateinfo_has_displacement(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    get has_velocity() {
        const ret = wasm.animationcontrollerwasm_loop_enabled(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    get has_acceleration() {
        const ret = wasm.stateinfo_has_acceleration(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    get has_stress() {
        const ret = wasm.stateinfo_has_stress(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    get has_strain() {
        const ret = wasm.stateinfo_has_strain(this.__wbg_ptr);
        return ret !== 0;
    }
}
if (Symbol.dispose) StateInfo.prototype[Symbol.dispose] = StateInfo.prototype.free;

const EXPECTED_RESPONSE_TYPES = new Set(['basic', 'cors', 'default']);

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);

            } catch (e) {
                const validResponse = module.ok && EXPECTED_RESPONSE_TYPES.has(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else {
                    throw e;
                }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);

    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };

        } else {
            return instance;
        }
    }
}

function __wbg_get_imports() {
    const imports = {};
    imports.wbg = {};
    imports.wbg.__wbg___wbindgen_throw_b855445ff6a94295 = function(arg0, arg1) {
        throw new Error(getStringFromWasm0(arg0, arg1));
    };
    imports.wbg.__wbg_error_7534b8e9a36f1ab4 = function(arg0, arg1) {
        let deferred0_0;
        let deferred0_1;
        try {
            deferred0_0 = arg0;
            deferred0_1 = arg1;
            console.error(getStringFromWasm0(arg0, arg1));
        } finally {
            wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
        }
    };
    imports.wbg.__wbg_error_a7f8fbb0523dae15 = function(arg0) {
        console.error(getObject(arg0));
    };
    imports.wbg.__wbg_length_58bec3c3f0487eb5 = function(arg0) {
        const ret = getObject(arg0).length;
        return ret;
    };
    imports.wbg.__wbg_length_69bca3cb64fc8748 = function(arg0) {
        const ret = getObject(arg0).length;
        return ret;
    };
    imports.wbg.__wbg_length_98176481f29eb789 = function(arg0) {
        const ret = getObject(arg0).length;
        return ret;
    };
    imports.wbg.__wbg_length_e70e9e6484b0952f = function(arg0) {
        const ret = getObject(arg0).length;
        return ret;
    };
    imports.wbg.__wbg_log_8cec76766b8c0e33 = function(arg0) {
        console.log(getObject(arg0));
    };
    imports.wbg.__wbg_new_8a6f238a6ece86ea = function() {
        const ret = new Error();
        return addHeapObject(ret);
    };
    imports.wbg.__wbg_new_with_length_28efd1ab3e435499 = function(arg0) {
        const ret = new Float32Array(arg0 >>> 0);
        return addHeapObject(ret);
    };
    imports.wbg.__wbg_new_with_length_cd045ed0a87d4dd6 = function(arg0) {
        const ret = new Float64Array(arg0 >>> 0);
        return addHeapObject(ret);
    };
    imports.wbg.__wbg_new_with_length_df9a19d083a824bc = function(arg0) {
        const ret = new Uint32Array(arg0 >>> 0);
        return addHeapObject(ret);
    };
    imports.wbg.__wbg_partinfo_new = function(arg0) {
        const ret = PartInfo.__wrap(arg0);
        return addHeapObject(ret);
    };
    imports.wbg.__wbg_prototypesetcall_2a6620b6922694b2 = function(arg0, arg1, arg2) {
        Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), getObject(arg2));
    };
    imports.wbg.__wbg_set_eaa55bcb7597ecca = function(arg0, arg1, arg2) {
        getObject(arg0).set(getArrayF32FromWasm0(arg1, arg2));
    };
    imports.wbg.__wbg_set_f671887e6f4acb15 = function(arg0, arg1, arg2) {
        getObject(arg0).set(getArrayF64FromWasm0(arg1, arg2));
    };
    imports.wbg.__wbg_set_fed9f2d08c1c01ae = function(arg0, arg1, arg2) {
        getObject(arg0).set(getArrayU32FromWasm0(arg1, arg2));
    };
    imports.wbg.__wbg_stack_0ed75d68575b0f3c = function(arg0, arg1) {
        const ret = getObject(arg1).stack;
        const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
        getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
    };
    imports.wbg.__wbg_warn_1d74dddbe2fd1dbb = function(arg0) {
        console.warn(getObject(arg0));
    };
    imports.wbg.__wbindgen_cast_2241b6af4c4b2941 = function(arg0, arg1) {
        // Cast intrinsic for `Ref(String) -> Externref`.
        const ret = getStringFromWasm0(arg0, arg1);
        return addHeapObject(ret);
    };
    imports.wbg.__wbindgen_object_drop_ref = function(arg0) {
        takeObject(arg0);
    };

    return imports;
}

function __wbg_finalize_init(instance, module) {
    wasm = instance.exports;
    __wbg_init.__wbindgen_wasm_module = module;
    cachedDataViewMemory0 = null;
    cachedFloat32ArrayMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;


    wasm.__wbindgen_start();
    return wasm;
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (typeof module !== 'undefined') {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();

    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }

    const instance = new WebAssembly.Instance(module, imports);

    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (typeof module_or_path !== 'undefined') {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (typeof module_or_path === 'undefined') {
        module_or_path = new URL('koodyna_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync };
export default __wbg_init;
