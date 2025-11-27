//! # koodyna-wasm
//!
//! WASM bindings for KooDynaViewer, enabling browser-based rendering.
//!
//! This crate provides JavaScript bindings via wasm-bindgen for:
//! - D3plot file parsing
//! - Mesh data access
//! - State data access
//! - Result data extraction

use koodyna_core::mesh::{Element, ElementType, Mesh, Node, Part};
use koodyna_core::types::Position;
use koodyna_parser::d3plot::{ControlData, D3plotReader, StateData};
use wasm_bindgen::prelude::*;

/// Initialize the WASM module (call once at startup)
#[wasm_bindgen(start)]
pub fn init() {
    // Set up panic hook for better error messages
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Get the library version
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Mesh information exposed to JavaScript
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub struct MeshInfo {
    node_count: usize,
    element_count: usize,
    part_count: usize,
    solid_count: usize,
    shell_count: usize,
    beam_count: usize,
}

#[wasm_bindgen]
impl MeshInfo {
    #[wasm_bindgen(getter)]
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    #[wasm_bindgen(getter)]
    pub fn element_count(&self) -> usize {
        self.element_count
    }

    #[wasm_bindgen(getter)]
    pub fn part_count(&self) -> usize {
        self.part_count
    }

    #[wasm_bindgen(getter)]
    pub fn solid_count(&self) -> usize {
        self.solid_count
    }

    #[wasm_bindgen(getter)]
    pub fn shell_count(&self) -> usize {
        self.shell_count
    }

    #[wasm_bindgen(getter)]
    pub fn beam_count(&self) -> usize {
        self.beam_count
    }
}

/// State information exposed to JavaScript
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub struct StateInfo {
    time: f64,
    has_displacement: bool,
    has_velocity: bool,
    has_acceleration: bool,
    has_stress: bool,
    has_strain: bool,
}

#[wasm_bindgen]
impl StateInfo {
    #[wasm_bindgen(getter)]
    pub fn time(&self) -> f64 {
        self.time
    }

    #[wasm_bindgen(getter)]
    pub fn has_displacement(&self) -> bool {
        self.has_displacement
    }

    #[wasm_bindgen(getter)]
    pub fn has_velocity(&self) -> bool {
        self.has_velocity
    }

    #[wasm_bindgen(getter)]
    pub fn has_acceleration(&self) -> bool {
        self.has_acceleration
    }

    #[wasm_bindgen(getter)]
    pub fn has_stress(&self) -> bool {
        self.has_stress
    }

    #[wasm_bindgen(getter)]
    pub fn has_strain(&self) -> bool {
        self.has_strain
    }
}

/// Bounding box information
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    min_x: f32,
    min_y: f32,
    min_z: f32,
    max_x: f32,
    max_y: f32,
    max_z: f32,
}

#[wasm_bindgen]
impl BoundingBox {
    #[wasm_bindgen(getter)]
    pub fn min_x(&self) -> f32 {
        self.min_x
    }

    #[wasm_bindgen(getter)]
    pub fn min_y(&self) -> f32 {
        self.min_y
    }

    #[wasm_bindgen(getter)]
    pub fn min_z(&self) -> f32 {
        self.min_z
    }

    #[wasm_bindgen(getter)]
    pub fn max_x(&self) -> f32 {
        self.max_x
    }

    #[wasm_bindgen(getter)]
    pub fn max_y(&self) -> f32 {
        self.max_y
    }

    #[wasm_bindgen(getter)]
    pub fn max_z(&self) -> f32 {
        self.max_z
    }

    /// Get the center of the bounding box
    pub fn center(&self) -> Vec<f32> {
        vec![
            (self.min_x + self.max_x) * 0.5,
            (self.min_y + self.max_y) * 0.5,
            (self.min_z + self.max_z) * 0.5,
        ]
    }

    /// Get the size of the bounding box
    pub fn size(&self) -> Vec<f32> {
        vec![
            self.max_x - self.min_x,
            self.max_y - self.min_y,
            self.max_z - self.min_z,
        ]
    }

    /// Get the diagonal length
    pub fn diagonal(&self) -> f32 {
        let dx = self.max_x - self.min_x;
        let dy = self.max_y - self.min_y;
        let dz = self.max_z - self.min_z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// Part information exposed to JavaScript
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct PartInfo {
    id: u32,
    name: Option<String>,
    element_count: usize,
    material_id: u32,
}

#[wasm_bindgen]
impl PartInfo {
    #[wasm_bindgen(getter)]
    pub fn id(&self) -> u32 {
        self.id
    }

    #[wasm_bindgen(getter)]
    pub fn name(&self) -> Option<String> {
        self.name.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn element_count(&self) -> usize {
        self.element_count
    }

    #[wasm_bindgen(getter)]
    pub fn material_id(&self) -> u32 {
        self.material_id
    }
}

/// D3plot reader exposed to JavaScript
#[wasm_bindgen]
pub struct D3plotReaderWasm {
    mesh: Mesh,
    states: Vec<StateData>,
    control: Option<ControlData>,
}

#[wasm_bindgen]
impl D3plotReaderWasm {
    /// Create a reader from an ArrayBuffer
    #[wasm_bindgen(constructor)]
    pub fn new(data: &[u8]) -> Result<D3plotReaderWasm, JsValue> {
        // Parse actual d3plot data from memory buffer
        let data_vec = data.to_vec();

        let mut reader = D3plotReader::from_bytes(data_vec)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse d3plot: {}", e)))?;

        // Read mesh (geometry)
        let mesh = reader.read_mesh()
            .map_err(|e| JsValue::from_str(&format!("Failed to read mesh: {}", e)))?;

        // Read all states (time-dependent data)
        let states = reader.read_all_states()
            .map_err(|e| JsValue::from_str(&format!("Failed to read states: {}", e)))?;

        let control = Some(reader.control().clone());

        Ok(D3plotReaderWasm {
            mesh,
            states,
            control,
        })
    }

    /// Create from multiple file buffers (for file families)
    ///
    /// buffers[0] = base file (d3plot)
    /// buffers[1..] = continuation files (d3plot01, d3plot02, ...)
    #[wasm_bindgen]
    pub fn from_buffers(buffers: Vec<js_sys::Uint8Array>) -> Result<D3plotReaderWasm, JsValue> {
        if buffers.is_empty() {
            return Err(JsValue::from_str("No buffers provided"));
        }

        // Parse base file
        let base_data = buffers[0].to_vec();
        let mut reader = D3plotReader::from_bytes(base_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse base d3plot: {}", e)))?;

        // Read mesh from base file
        let mesh = reader.read_mesh()
            .map_err(|e| JsValue::from_str(&format!("Failed to read mesh: {}", e)))?;

        // Read states from base file (continue even if fails)
        let mut all_states = reader.read_all_states().unwrap_or_else(|e| {
            web_sys::console::warn_1(&format!("Warning: Failed to read base states: {}", e).into());
            Vec::new()
        });

        web_sys::console::log_1(
            &format!("[D3plot] Base file: {} states loaded", all_states.len()).into(),
        );

        // Read states from continuation files (continue even if some fail)
        for (i, buffer) in buffers.iter().enumerate().skip(1) {
            let family_data = buffer.to_vec();
            match reader.read_states_from_family_bytes(family_data) {
                Ok(family_states) => {
                    web_sys::console::log_1(
                        &format!("[D3plot] Family file {}: {} states loaded", i, family_states.len()).into(),
                    );
                    all_states.extend(family_states);
                }
                Err(e) => {
                    web_sys::console::warn_1(
                        &format!("Warning: Failed to read family file {}: {}", i, e).into(),
                    );
                    // Continue with other files
                }
            }
        }

        // Log control data for debugging
        let ctrl = reader.control();
        web_sys::console::log_1(
            &format!(
                "[D3plot] Control: NDIM={} NUMNP={} NND={} ENN={} IT={} IU={} IV={} IA={}",
                ctrl.ndim, ctrl.numnp, ctrl.nnd, ctrl.enn, ctrl.it, ctrl.iu, ctrl.iv, ctrl.ia
            ).into(),
        );
        web_sys::console::log_1(
            &format!(
                "[D3plot] Control: NEL4={} NV2D={} NEL8={} NV3D={} NGLBV={}",
                ctrl.nel4, ctrl.nv2d, ctrl.nel8, ctrl.nv3d, ctrl.nglbv
            ).into(),
        );

        // Log total state count and first few time values
        web_sys::console::log_1(
            &format!("[D3plot] Total states loaded: {}", all_states.len()).into(),
        );

        // Log first 5 and last 5 time values for verification
        if !all_states.is_empty() {
            let times: Vec<String> = all_states.iter()
                .take(5)
                .map(|s| format!("{:.6e}", s.time))
                .collect();
            web_sys::console::log_1(
                &format!("[D3plot] First 5 times: {:?}", times).into(),
            );

            if all_states.len() > 5 {
                let last_times: Vec<String> = all_states.iter()
                    .skip(all_states.len().saturating_sub(5))
                    .map(|s| format!("{:.6e}", s.time))
                    .collect();
                web_sys::console::log_1(
                    &format!("[D3plot] Last 5 times: {:?}", last_times).into(),
                );
            }

            // Log shell_data and displacement info for first state
            if let Some(first_state) = all_states.get(0) {
                // Log shell_data info
                if let Some(ref shell_data) = first_state.shell_data {
                    let expected_len = ctrl.nel4 as usize * ctrl.nv2d as usize;
                    web_sys::console::log_1(
                        &format!("[D3plot] State 0 shell_data: len={}, expected={} (NEL4*NV2D)",
                                 shell_data.len(), expected_len).into(),
                    );
                    if !shell_data.is_empty() {
                        let min_val = shell_data.iter().cloned().fold(f32::INFINITY, f32::min);
                        let max_val = shell_data.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                        web_sys::console::log_1(
                            &format!("[D3plot] Shell data range: min={:.2}, max={:.2}", min_val, max_val).into(),
                        );
                    }
                } else {
                    web_sys::console::log_1(
                        &format!("[D3plot] State 0: No shell_data (NEL4={}, NV2D={})", ctrl.nel4, ctrl.nv2d).into()
                    );
                }

                if let Some(ref displacements) = first_state.node_displacements {
                    let expected_len = ctrl.numnp as usize * 3; // effective_ndim is always 3 for NDIM=4,5,7
                    web_sys::console::log_1(
                        &format!("[D3plot] State 0 displacements: len={}, expected={} (numnp*3)",
                                 displacements.len(), expected_len).into(),
                    );
                    // Show first few displacement values
                    if displacements.len() >= 9 {
                        web_sys::console::log_1(
                            &format!("[D3plot] First 3 nodes disp: [{:.4}, {:.4}, {:.4}], [{:.4}, {:.4}, {:.4}], [{:.4}, {:.4}, {:.4}]",
                                     displacements[0], displacements[1], displacements[2],
                                     displacements[3], displacements[4], displacements[5],
                                     displacements[6], displacements[7], displacements[8]).into(),
                        );
                    }
                    // Show displacement range (min/max)
                    if !displacements.is_empty() {
                        let min_val = displacements.iter().cloned().fold(f32::INFINITY, f32::min);
                        let max_val = displacements.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                        web_sys::console::log_1(
                            &format!("[D3plot] Displacement range: min={:.6}, max={:.6}", min_val, max_val).into(),
                        );
                    }
                } else {
                    web_sys::console::log_1(&"[D3plot] State 0: No displacement data".into());
                }
            }
        }

        // Log mesh node count vs control numnp
        web_sys::console::log_1(
            &format!("[D3plot] Mesh nodes: {}, Control NUMNP: {}", mesh.node_count(), ctrl.numnp).into(),
        );

        let control = Some(reader.control().clone());

        let result = D3plotReaderWasm {
            mesh,
            states: all_states,
            control,
        };

        // Automatically validate all states after loading
        result.validate_all_states();

        Ok(result)
    }

    /// Get mesh information
    pub fn get_mesh_info(&self) -> MeshInfo {
        let counts = self.mesh.element_count_by_type();
        MeshInfo {
            node_count: self.mesh.node_count(),
            element_count: self.mesh.element_count(),
            part_count: self.mesh.part_count(),
            solid_count: counts.solids,
            shell_count: counts.shells,
            beam_count: counts.beams,
        }
    }

    /// Get bounding box
    pub fn get_bounding_box(&mut self) -> Option<BoundingBox> {
        self.mesh.bounding_box().map(|bb| BoundingBox {
            min_x: bb.min.x,
            min_y: bb.min.y,
            min_z: bb.min.z,
            max_x: bb.max.x,
            max_y: bb.max.y,
            max_z: bb.max.z,
        })
    }

    /// Get node coordinates as Float32Array [x0, y0, z0, x1, y1, z1, ...]
    /// IMPORTANT: Uses copy_from to copy data to JS heap, avoiding WASM memory view issues
    pub fn get_nodes(&self) -> js_sys::Float32Array {
        let data: Vec<f32> = self
            .mesh
            .nodes
            .iter()
            .flat_map(|n| vec![n.position.x, n.position.y, n.position.z])
            .collect();

        // Use copy_from instead of from() to ensure data is copied to JS heap
        // from() creates a view into WASM memory which can become invalid
        let js_array = js_sys::Float32Array::new_with_length(data.len() as u32);
        js_array.copy_from(&data);
        js_array
    }

    /// Get node IDs as Uint32Array
    pub fn get_node_ids(&self) -> js_sys::Uint32Array {
        let ids: Vec<u32> = self.mesh.nodes.iter().map(|n| n.id).collect();
        let js_array = js_sys::Uint32Array::new_with_length(ids.len() as u32);
        js_array.copy_from(&ids);
        js_array
    }

    /// Get element connectivity as Uint32Array
    /// Format: [elem_id, part_id, type, num_nodes, n0, n1, ..., elem_id, ...]
    pub fn get_elements(&self) -> js_sys::Uint32Array {
        // Return simple triangle indices for rendering: [n0, n1, n2, n0, n1, n2, ...]
        let mut indices: Vec<u32> = Vec::new();

        for elem in &self.mesh.elements {
            let nodes = &elem.node_indices;
            match nodes.len() {
                3 => {
                    // Triangle
                    indices.push(nodes[0] as u32);
                    indices.push(nodes[1] as u32);
                    indices.push(nodes[2] as u32);
                }
                4 => {
                    // Quad -> 2 triangles
                    indices.push(nodes[0] as u32);
                    indices.push(nodes[1] as u32);
                    indices.push(nodes[2] as u32);
                    indices.push(nodes[0] as u32);
                    indices.push(nodes[2] as u32);
                    indices.push(nodes[3] as u32);
                }
                8 => {
                    // LS-DYNA degenerate solid detection:
                    // - Hex: 8 unique nodes
                    // - Wedge/Prism: nodes[4..8] are collapsed (nodes 4,5,6,7 same as some of 0,1,2,3)
                    // - Tetrahedron: nodes 4,5,6,7 all equal to node 3 (pattern: n0,n1,n2,n3,n3,n3,n3,n3)
                    //
                    // Check if this is a collapsed tetrahedron pattern:
                    // In LS-DYNA, tet from hex: nodes[3] = nodes[4] = nodes[5] = nodes[6] = nodes[7]
                    let is_tet_pattern = nodes[4] == nodes[3] &&
                                         nodes[5] == nodes[3] &&
                                         nodes[6] == nodes[3] &&
                                         nodes[7] == nodes[3];

                    if is_tet_pattern {
                        // Tetrahedron: 4 triangular faces using nodes[0..4]
                        let n0 = nodes[0] as u32;
                        let n1 = nodes[1] as u32;
                        let n2 = nodes[2] as u32;
                        let n3 = nodes[3] as u32;
                        // Face 0: 0-2-1 (base, looking from outside)
                        indices.push(n0);
                        indices.push(n2);
                        indices.push(n1);
                        // Face 1: 0-1-3
                        indices.push(n0);
                        indices.push(n1);
                        indices.push(n3);
                        // Face 2: 1-2-3
                        indices.push(n1);
                        indices.push(n2);
                        indices.push(n3);
                        // Face 3: 0-3-2
                        indices.push(n0);
                        indices.push(n3);
                        indices.push(n2);
                    } else {
                        // Check for wedge/prism pattern (6 unique nodes)
                        // Wedge: nodes[4,5] collapsed to nodes[0,1] (top triangle),
                        // and nodes[6,7] collapsed to nodes[2,3] (bottom triangle)
                        // Or other wedge patterns...

                        // Count unique nodes
                        let mut unique_nodes: Vec<usize> = Vec::new();
                        for &n in nodes {
                            if !unique_nodes.contains(&n) {
                                unique_nodes.push(n);
                            }
                        }

                        match unique_nodes.len() {
                            4 => {
                                // Degenerate pattern not matching tet pattern above
                                // Use first 4 unique nodes as tetrahedron
                                let n0 = unique_nodes[0] as u32;
                                let n1 = unique_nodes[1] as u32;
                                let n2 = unique_nodes[2] as u32;
                                let n3 = unique_nodes[3] as u32;
                                // Face 0: 0-2-1
                                indices.push(n0);
                                indices.push(n2);
                                indices.push(n1);
                                // Face 1: 0-1-3
                                indices.push(n0);
                                indices.push(n1);
                                indices.push(n3);
                                // Face 2: 1-2-3
                                indices.push(n1);
                                indices.push(n2);
                                indices.push(n3);
                                // Face 3: 0-3-2
                                indices.push(n0);
                                indices.push(n3);
                                indices.push(n2);
                            }
                            5 | 6 | 7 => {
                                // Degenerate hex (wedge, pyramid, etc.)
                                // Use external faces only - simplified triangulation
                                // For now, triangulate all unique nodes as a fan
                                // This is a fallback that may not be topologically correct
                                // but avoids the "flying faces" issue
                                for i in 1..unique_nodes.len() - 1 {
                                    indices.push(unique_nodes[0] as u32);
                                    indices.push(unique_nodes[i] as u32);
                                    indices.push(unique_nodes[i + 1] as u32);
                                }
                            }
                            8 => {
                                // Full hex -> 12 triangles (6 quad faces)
                                // Standard LS-DYNA hex node ordering
                                let faces: [(usize, usize, usize, usize); 6] = [
                                    (0, 3, 2, 1), // face 1 (nodes 1,4,3,2 in 1-based)
                                    (4, 5, 6, 7), // face 2 (nodes 5,6,7,8 in 1-based)
                                    (0, 1, 5, 4), // face 3
                                    (2, 3, 7, 6), // face 4
                                    (0, 4, 7, 3), // face 5
                                    (1, 2, 6, 5), // face 6
                                ];
                                for (a, b, c, d) in faces {
                                    indices.push(nodes[a] as u32);
                                    indices.push(nodes[b] as u32);
                                    indices.push(nodes[c] as u32);
                                    indices.push(nodes[a] as u32);
                                    indices.push(nodes[c] as u32);
                                    indices.push(nodes[d] as u32);
                                }
                            }
                            _ => {
                                // Very degenerate (< 4 nodes), skip
                            }
                        }
                    }
                }
                _ => {
                    // For other element types, triangulate from first vertex
                    for i in 1..nodes.len().saturating_sub(1) {
                        indices.push(nodes[0] as u32);
                        indices.push(nodes[i] as u32);
                        indices.push(nodes[i + 1] as u32);
                    }
                }
            }
        }

        // Use copy_from to copy data to JS heap
        let js_array = js_sys::Uint32Array::new_with_length(indices.len() as u32);
        js_array.copy_from(&indices);
        js_array
    }

    /// Get part information
    pub fn get_parts(&self) -> Vec<PartInfo> {
        self.mesh
            .parts
            .iter()
            .map(|p| PartInfo {
                id: p.id,
                name: p.name.clone(),
                element_count: p.element_indices.len(),
                material_id: p.material_id,
            })
            .collect()
    }

    /// Get part IDs
    pub fn get_part_ids(&self) -> js_sys::Uint32Array {
        let ids: Vec<u32> = self.mesh.parts.iter().map(|p| p.id).collect();
        let js_array = js_sys::Uint32Array::new_with_length(ids.len() as u32);
        js_array.copy_from(&ids);
        js_array
    }

    /// Get state count
    pub fn get_state_count(&self) -> usize {
        self.states.len()
    }

    /// Get state information
    pub fn get_state_info(&self, state_index: usize) -> Option<StateInfo> {
        self.states.get(state_index).map(|state| StateInfo {
            time: state.time,
            has_displacement: state.node_displacements.as_ref().map_or(false, |v| !v.is_empty()),
            has_velocity: state.node_velocities.as_ref().map_or(false, |v| !v.is_empty()),
            has_acceleration: state.node_accelerations.as_ref().map_or(false, |v| !v.is_empty()),
            has_stress: state.shell_data.as_ref().map_or(false, |v| !v.is_empty()),
            has_strain: state.solid_data.as_ref().map_or(false, |v| !v.is_empty()),
        })
    }

    /// Get time value for a state
    pub fn get_time(&self, state_index: usize) -> f64 {
        self.states
            .get(state_index)
            .map(|s| s.time)
            .unwrap_or(0.0)
    }

    /// Get all time values
    pub fn get_times(&self) -> js_sys::Float64Array {
        let times: Vec<f64> = self.states.iter().map(|s| s.time).collect();
        let js_array = js_sys::Float64Array::new_with_length(times.len() as u32);
        js_array.copy_from(&times);
        js_array
    }

    /// Get node displacements for a state [dx0, dy0, dz0, dx1, dy1, dz1, ...]
    /// State data contains absolute coordinates (deformed positions).
    /// This function computes actual displacements by subtracting initial positions.
    pub fn get_displacements(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref positions) = state.node_displacements {
                // State data contains absolute coordinates (deformed positions)
                // Compute displacement by subtracting initial position
                let data: Vec<f32> = self
                    .mesh
                    .nodes
                    .iter()
                    .enumerate()
                    .flat_map(|(i, n)| {
                        let base = i * 3;
                        let x = positions.get(base).copied().unwrap_or(0.0);
                        let y = positions.get(base + 1).copied().unwrap_or(0.0);
                        let z = positions.get(base + 2).copied().unwrap_or(0.0);
                        vec![x - n.position.x, y - n.position.y, z - n.position.z]
                    })
                    .collect();
                let js_array = js_sys::Float32Array::new_with_length(data.len() as u32);
                js_array.copy_from(&data);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get node velocities for a state
    pub fn get_velocities(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref velocities) = state.node_velocities {
                let js_array = js_sys::Float32Array::new_with_length(velocities.len() as u32);
                js_array.copy_from(velocities);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get node accelerations for a state
    pub fn get_accelerations(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref accelerations) = state.node_accelerations {
                let js_array = js_sys::Float32Array::new_with_length(accelerations.len() as u32);
                js_array.copy_from(accelerations);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get shell element data for a state (raw data)
    /// The shell_data contains NV2D values per shell element
    pub fn get_shell_data(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref shell_data) = state.shell_data {
                let js_array = js_sys::Float32Array::new_with_length(shell_data.len() as u32);
                js_array.copy_from(shell_data);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get solid element data for a state (raw data)
    /// The solid_data contains NV3D values per solid element
    pub fn get_solid_data(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref solid_data) = state.solid_data {
                let js_array = js_sys::Float32Array::new_with_length(solid_data.len() as u32);
                js_array.copy_from(solid_data);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get beam element data for a state (raw data)
    pub fn get_beam_data(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref beam_data) = state.beam_data {
                let js_array = js_sys::Float32Array::new_with_length(beam_data.len() as u32);
                js_array.copy_from(beam_data);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get deformed node positions for a state
    /// Note: d3plot state data stores absolute coordinates (deformed positions), not displacements.
    /// This is equivalent to IU=1 behavior in LS-DYNA - state data contains coordinates directly.
    pub fn get_deformed_nodes(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref positions) = state.node_displacements {
                // Debug: log for first 20 frames (to catch file boundary) or every 50 frames
                if state_index < 20 || state_index % 50 == 0 {
                    let mesh_nodes_len = self.mesh.node_count() * 3;
                    let state_positions_len = positions.len();

                    // Check data range
                    let min_val = positions.iter().cloned().fold(f32::INFINITY, f32::min);
                    let max_val = positions.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

                    // Get Vec pointer for debugging
                    let ptr = positions.as_ptr() as usize;

                    web_sys::console::log_1(&format!(
                        "[WASM] get_deformed_nodes({}): mesh_nodes={}, state_positions={}, range=[{:.2}, {:.2}], ptr=0x{:x}",
                        state_index, mesh_nodes_len, state_positions_len, min_val, max_val, ptr
                    ).into());

                    // Log first node
                    if positions.len() >= 3 {
                        web_sys::console::log_1(&format!(
                            "[WASM] state {} node0: ({:.4}, {:.4}, {:.4})",
                            state_index, positions[0], positions[1], positions[2]
                        ).into());
                    }
                }

                // State data contains absolute coordinates (deformed positions)
                // Return them directly without adding to initial positions
                // IMPORTANT: Use copy_from to ensure data is copied to JS, not just a view
                // Views can become invalid when WASM memory grows
                let js_array = js_sys::Float32Array::new_with_length(positions.len() as u32);
                js_array.copy_from(positions);
                js_array
            } else {
                // State exists but has no displacement data
                // This should NOT happen for valid d3plot files
                // Log error and return empty array to avoid confusion
                web_sys::console::error_1(&format!(
                    "[WASM] get_deformed_nodes({}): STATE HAS NO DISPLACEMENT DATA! Total states: {}",
                    state_index, self.states.len()
                ).into());
                // Return empty array to signal error - caller should handle this
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            // Invalid state index - beyond loaded states
            web_sys::console::error_1(&format!(
                "[WASM] get_deformed_nodes({}): INVALID STATE INDEX! Total states: {}",
                state_index, self.states.len()
            ).into());
            // Return empty array to signal error
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Validate all state data and log any anomalies
    /// Call this after loading to check data integrity
    pub fn validate_all_states(&self) {
        let expected_len = self.mesh.node_count() * 3;
        let mut bad_states: Vec<usize> = Vec::new();

        web_sys::console::log_1(&format!(
            "[WASM] Validating {} states, expected positions length: {}",
            self.states.len(), expected_len
        ).into());

        for (i, state) in self.states.iter().enumerate() {
            if let Some(ref positions) = state.node_displacements {
                let len = positions.len();

                // Check length
                if len != expected_len {
                    web_sys::console::error_1(&format!(
                        "[WASM] State {}: LENGTH MISMATCH! got={}, expected={}",
                        i, len, expected_len
                    ).into());
                    bad_states.push(i);
                    continue;
                }

                // Check for NaN/Inf
                let mut nan_count = 0;
                let mut inf_count = 0;
                let mut min_val = f32::INFINITY;
                let mut max_val = f32::NEG_INFINITY;

                for &v in positions.iter() {
                    if v.is_nan() {
                        nan_count += 1;
                    } else if v.is_infinite() {
                        inf_count += 1;
                    } else {
                        if v < min_val { min_val = v; }
                        if v > max_val { max_val = v; }
                    }
                }

                // Check for suspicious values (outside reasonable range)
                // For typical crash simulations, coordinates shouldn't exceed ~1000
                let is_bad = nan_count > 0 || inf_count > 0 ||
                             min_val < -1000.0 || max_val > 1000.0 ||
                             (max_val - min_val) > 1000.0;

                if is_bad {
                    web_sys::console::warn_1(&format!(
                        "[WASM] State {}: SUSPICIOUS DATA range=[{:.2}, {:.2}], NaN={}, Inf={}, node0=({:.4}, {:.4}, {:.4})",
                        i, min_val, max_val, nan_count, inf_count,
                        positions[0], positions[1], positions[2]
                    ).into());
                    bad_states.push(i);
                }
            } else {
                web_sys::console::warn_1(&format!(
                    "[WASM] State {}: NO DISPLACEMENT DATA",
                    i
                ).into());
                bad_states.push(i);
            }
        }

        if bad_states.is_empty() {
            web_sys::console::log_1(&format!(
                "[WASM] All {} states validated successfully!",
                self.states.len()
            ).into());
        } else {
            web_sys::console::error_1(&format!(
                "[WASM] Found {} bad states: {:?}",
                bad_states.len(),
                if bad_states.len() <= 20 {
                    format!("{:?}", bad_states)
                } else {
                    format!("{:?}...", &bad_states[..20])
                }
            ).into());
        }
    }

    /// Get displacement magnitude for a state
    /// State data contains absolute coordinates (deformed positions).
    /// Displacement = deformed_position - initial_position
    pub fn get_displacement_magnitude(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref positions) = state.node_displacements {
                // State data contains absolute coordinates (deformed positions)
                // Compute displacement by subtracting initial position
                let data: Vec<f32> = self
                    .mesh
                    .nodes
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let base = i * 3;
                        let x = positions.get(base).copied().unwrap_or(0.0);
                        let y = positions.get(base + 1).copied().unwrap_or(0.0);
                        let z = positions.get(base + 2).copied().unwrap_or(0.0);
                        let dx = x - n.position.x;
                        let dy = y - n.position.y;
                        let dz = z - n.position.z;
                        (dx * dx + dy * dy + dz * dz).sqrt()
                    })
                    .collect();
                // Use copy_from instead of from() to ensure data is copied to JS heap
                let js_array = js_sys::Float32Array::new_with_length(data.len() as u32);
                js_array.copy_from(&data);
                js_array
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get smoothed node-averaged scalar values from element data
    /// This converts element-based values (like stress) to node-based values
    /// for smooth contour rendering.
    ///
    /// # Arguments
    /// * `element_values` - Float32Array of element scalar values (one per element)
    ///
    /// # Returns
    /// Float32Array of node scalar values (smoothly averaged at shared nodes)
    pub fn get_smooth_node_scalars(&self, element_values: &[f32]) -> js_sys::Float32Array {
        let node_count = self.mesh.node_count();

        // Build connectivity array for elements
        let mut connectivity: Vec<u32> = Vec::new();
        let mut nodes_per_elem = 4; // Assume quads by default

        for elem in &self.mesh.elements {
            for &idx in &elem.node_indices {
                connectivity.push(idx as u32);
            }
            // Pad to 4 nodes if needed (for triangles)
            while connectivity.len() % 4 != 0 {
                connectivity.push(*elem.node_indices.last().unwrap_or(&0) as u32);
            }
        }

        // Use equal weighting for node averaging
        let node_scalars = element_to_node_averaging_simple(
            element_values,
            &connectivity,
            node_count,
            nodes_per_elem,
        );

        // Use copy_from instead of from() to ensure data is copied to JS heap
        let js_array = js_sys::Float32Array::new_with_length(node_scalars.len() as u32);
        js_array.copy_from(&node_scalars);
        js_array
    }

    /// Get smooth normals computed by averaging face normals at each node
    pub fn get_smooth_normals(&self) -> js_sys::Float32Array {
        let node_count = self.mesh.node_count();

        // Get node coordinates
        let nodes: Vec<f32> = self
            .mesh
            .nodes
            .iter()
            .flat_map(|n| vec![n.position.x, n.position.y, n.position.z])
            .collect();

        // Build connectivity
        let mut connectivity: Vec<u32> = Vec::new();
        for elem in &self.mesh.elements {
            for &idx in &elem.node_indices {
                connectivity.push(idx as u32);
            }
            while connectivity.len() % 4 != 0 {
                connectivity.push(*elem.node_indices.last().unwrap_or(&0) as u32);
            }
        }

        // Calculate smooth normals
        let normals = calculate_smooth_normals_simple(&connectivity, &nodes, node_count, 4);

        // Use copy_from instead of from() to ensure data is copied to JS heap
        let js_array = js_sys::Float32Array::new_with_length(normals.len() as u32);
        js_array.copy_from(&normals);
        js_array
    }

    /// Get smoothed shell data at nodes (for smooth contour rendering)
    /// This smooths raw shell element data to node values
    pub fn get_smooth_shell_data(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref shell_data) = state.shell_data {
                if shell_data.is_empty() {
                    return js_sys::Float32Array::new_with_length(0);
                }
                self.get_smooth_node_scalars(shell_data)
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Get Von Mises stress as node-based values (for smooth contour rendering)
    ///
    /// Supports both shell and solid elements:
    ///
    /// Shell data structure (per element, NV2D values):
    /// - For each integration point (MAXINT times):
    ///   - 6 stress components: σx, σy, σz, σxy, σyz, σzx (if IOSHL[0]=1)
    ///   - 1 plastic strain (if IOSHL[1]=1)
    ///   - NEIPS history variables
    /// - 8 force resultants (if IOSHL[2]=1)
    /// - 4 values (if IOSHL[3]=1)
    /// - 12 strain values (if ISTRN=1)
    ///
    /// Solid data structure (per element, NV3D values):
    /// - 6 stress components: σx, σy, σz, σxy, σyz, σzx
    /// - 1 plastic strain
    /// - NEIPH history variables
    pub fn get_von_mises_stress(&self, state_index: usize) -> js_sys::Float32Array {
        let state = match self.states.get(state_index) {
            Some(s) => s,
            None => {
                web_sys::console::warn_1(&format!("[VM] No state at index {}", state_index).into());
                return js_sys::Float32Array::new_with_length(0);
            }
        };

        let control = match self.control.as_ref() {
            Some(c) => c,
            None => {
                web_sys::console::warn_1(&"[VM] No control data".into());
                return js_sys::Float32Array::new_with_length(0);
            }
        };

        // Check if we have solid or shell data
        let has_shell = state.shell_data.as_ref().map_or(false, |d| !d.is_empty());
        let has_solid = state.solid_data.as_ref().map_or(false, |d| !d.is_empty());

        web_sys::console::log_1(&format!(
            "[VM] state={} has_shell={} has_solid={} NEL4={} NEL8={} NV2D={} NV3D={}",
            state_index, has_shell, has_solid,
            control.nel4, control.nel8.unsigned_abs(), control.nv2d, control.nv3d
        ).into());

        if has_solid {
            // Process solid elements
            return self.get_von_mises_stress_solid(state, control);
        } else if has_shell {
            // Process shell elements
            return self.get_von_mises_stress_shell(state, control);
        } else {
            web_sys::console::warn_1(&format!("[VM] No shell_data or solid_data for state {}", state_index).into());
            return js_sys::Float32Array::new_with_length(0);
        }
    }

    /// Calculate Von Mises stress for solid elements
    fn get_von_mises_stress_solid(&self, state: &StateData, control: &ControlData) -> js_sys::Float32Array {
        let solid_data = match state.solid_data.as_ref() {
            Some(data) if !data.is_empty() => data,
            _ => return js_sys::Float32Array::new_with_length(0),
        };

        let nel8 = control.nel8.unsigned_abs() as usize;
        let nv3d = control.nv3d as usize;

        web_sys::console::log_1(&format!(
            "[VM-Solid] NEL8={} NV3D={} NEIPH={} solid_data.len={}",
            nel8, nv3d, control.neiph, solid_data.len()
        ).into());

        if nel8 == 0 || nv3d < 7 {
            web_sys::console::warn_1(&"[VM-Solid] NEL8=0 or NV3D<7, no stress data".into());
            return js_sys::Float32Array::new_with_length(0);
        }

        // Calculate Von Mises stress for each solid element
        // Solid data format: 6 stress + 1 plastic strain + NEIPH history per element
        let mut element_vm: Vec<f32> = Vec::with_capacity(nel8);

        for elem_idx in 0..nel8 {
            let base = elem_idx * nv3d;

            // Check bounds
            if base + 6 > solid_data.len() {
                web_sys::console::warn_1(&format!(
                    "[VM-Solid] Out of bounds at elem {} base={} solid_data.len={}",
                    elem_idx, base, solid_data.len()
                ).into());
                break;
            }

            // Read 6 stress components (indices 0-5 in solid data)
            let sigma_x = solid_data[base];
            let sigma_y = solid_data[base + 1];
            let sigma_z = solid_data[base + 2];
            let sigma_xy = solid_data[base + 3];
            let sigma_yz = solid_data[base + 4];
            let sigma_zx = solid_data[base + 5];

            // Calculate Von Mises stress:
            // σvm = sqrt(0.5 * [(σx-σy)² + (σy-σz)² + (σz-σx)² + 6*(σxy² + σyz² + σzx²)])
            let term1 = (sigma_x - sigma_y).powi(2);
            let term2 = (sigma_y - sigma_z).powi(2);
            let term3 = (sigma_z - sigma_x).powi(2);
            let term4 = 6.0 * (sigma_xy.powi(2) + sigma_yz.powi(2) + sigma_zx.powi(2));
            let vm = ((term1 + term2 + term3 + term4) / 2.0).sqrt();

            element_vm.push(vm);
        }

        // Log element VM stats
        if !element_vm.is_empty() {
            let vm_min = element_vm.iter().cloned().fold(f32::INFINITY, f32::min);
            let vm_max = element_vm.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            web_sys::console::log_1(&format!(
                "[VM-Solid] element_vm: count={} range=[{:.2e}, {:.2e}] first3=[{:.2e}, {:.2e}, {:.2e}]",
                element_vm.len(), vm_min, vm_max,
                element_vm.get(0).unwrap_or(&0.0),
                element_vm.get(1).unwrap_or(&0.0),
                element_vm.get(2).unwrap_or(&0.0)
            ).into());
        }

        // Convert element-based Von Mises to node-based by averaging
        let node_count = self.mesh.node_count();

        // Build element->node connectivity for solid elements (Solid8)
        let solid_elements: Vec<_> = self.mesh.elements.iter()
            .filter(|e| matches!(e.element_type, ElementType::Solid8))
            .collect();

        web_sys::console::log_1(&format!(
            "[VM-Solid] solid_elements={} (NEL8={}) node_count={} mesh.elements={}",
            solid_elements.len(), nel8, node_count, self.mesh.elements.len()
        ).into());

        // Accumulate values at nodes
        let mut node_values = vec![0.0f64; node_count];
        let mut node_counts = vec![0u32; node_count];

        for (elem_idx, elem) in solid_elements.iter().enumerate() {
            if elem_idx >= element_vm.len() {
                break;
            }
            let vm = element_vm[elem_idx] as f64;

            for &node_idx in &elem.node_indices {
                if node_idx < node_count {
                    node_values[node_idx] += vm;
                    node_counts[node_idx] += 1;
                }
            }
        }

        // Compute averages
        let result: Vec<f32> = node_values
            .iter()
            .zip(node_counts.iter())
            .map(|(&sum, &count)| {
                if count > 0 {
                    (sum / count as f64) as f32
                } else {
                    0.0
                }
            })
            .collect();

        // Log result stats
        let nonzero_count = result.iter().filter(|&&v| v > 0.0).count();
        let result_min = result.iter().cloned().filter(|&v| v > 0.0).fold(f32::INFINITY, f32::min);
        let result_max = result.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        web_sys::console::log_1(&format!(
            "[VM-Solid] Result: len={} nonzero={} range=[{:.2e}, {:.2e}]",
            result.len(), nonzero_count, result_min, result_max
        ).into());

        let js_array = js_sys::Float32Array::new_with_length(result.len() as u32);
        js_array.copy_from(&result);
        js_array
    }

    /// Calculate Von Mises stress for shell elements
    fn get_von_mises_stress_shell(&self, state: &StateData, control: &ControlData) -> js_sys::Float32Array {
        let shell_data = match state.shell_data.as_ref() {
            Some(data) if !data.is_empty() => data,
            _ => return js_sys::Float32Array::new_with_length(0),
        };

        let nel4 = control.nel4 as usize;
        let nv2d = control.nv2d as usize;

        web_sys::console::log_1(&format!(
            "[VM-Shell] NEL4={} NV2D={} MAXINT={} IOSHL=[{},{},{},{}] NEIPS={} shell_data.len={}",
            nel4, nv2d, control.maxint,
            control.ioshl[0], control.ioshl[1], control.ioshl[2], control.ioshl[3],
            control.neips, shell_data.len()
        ).into());

        if nel4 == 0 || nv2d == 0 {
            web_sys::console::warn_1(&"[VM-Shell] NEL4 or NV2D is 0".into());
            return js_sys::Float32Array::new_with_length(0);
        }

        // Calculate Von Mises stress for each shell element
        let mut element_vm: Vec<f32> = Vec::with_capacity(nel4);

        let has_stress = control.ioshl[0] != 0;
        if !has_stress {
            web_sys::console::warn_1(&"[VM-Shell] IOSHL[0]=0, no stress data".into());
            return js_sys::Float32Array::new_with_length(0);
        }

        let values_per_ip = 6 * control.ioshl[0] as usize
            + control.ioshl[1] as usize
            + control.neips as usize;
        let maxint = control.maxint.max(1) as usize;

        web_sys::console::log_1(&format!(
            "[VM-Shell] values_per_ip={} maxint={} expected_per_elem={}",
            values_per_ip, maxint, nv2d
        ).into());

        for elem_idx in 0..nel4 {
            let base = elem_idx * nv2d;
            let mut vm_sum = 0.0f32;
            let mut count = 0;

            for ip in 0..maxint {
                let ip_start = base + ip * values_per_ip;

                if ip_start + 6 > shell_data.len() {
                    break;
                }

                let sigma_x = shell_data[ip_start];
                let sigma_y = shell_data[ip_start + 1];
                let sigma_z = shell_data[ip_start + 2];
                let sigma_xy = shell_data[ip_start + 3];
                let sigma_yz = shell_data[ip_start + 4];
                let sigma_zx = shell_data[ip_start + 5];

                let term1 = (sigma_x - sigma_y).powi(2);
                let term2 = (sigma_y - sigma_z).powi(2);
                let term3 = (sigma_z - sigma_x).powi(2);
                let term4 = 6.0 * (sigma_xy.powi(2) + sigma_yz.powi(2) + sigma_zx.powi(2));
                let vm = ((term1 + term2 + term3 + term4) / 2.0).sqrt();

                vm_sum += vm;
                count += 1;
            }

            let avg_vm = if count > 0 { vm_sum / count as f32 } else { 0.0 };
            element_vm.push(avg_vm);
        }

        if !element_vm.is_empty() {
            let vm_min = element_vm.iter().cloned().fold(f32::INFINITY, f32::min);
            let vm_max = element_vm.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            web_sys::console::log_1(&format!(
                "[VM-Shell] element_vm: count={} range=[{:.2}, {:.2}] first3=[{:.2}, {:.2}, {:.2}]",
                element_vm.len(), vm_min, vm_max,
                element_vm.get(0).unwrap_or(&0.0),
                element_vm.get(1).unwrap_or(&0.0),
                element_vm.get(2).unwrap_or(&0.0)
            ).into());
        }

        let node_count = self.mesh.node_count();

        let shell_elements: Vec<_> = self.mesh.elements.iter()
            .filter(|e| matches!(e.element_type, ElementType::Shell3 | ElementType::Shell4))
            .collect();

        web_sys::console::log_1(&format!(
            "[VM-Shell] shell_elements={} (NEL4={}) node_count={} mesh.elements={}",
            shell_elements.len(), nel4, node_count, self.mesh.elements.len()
        ).into());

        let mut node_values = vec![0.0f64; node_count];
        let mut node_counts = vec![0u32; node_count];

        for (elem_idx, elem) in shell_elements.iter().enumerate() {
            if elem_idx >= element_vm.len() {
                break;
            }
            let vm = element_vm[elem_idx] as f64;

            for &node_idx in &elem.node_indices {
                if node_idx < node_count {
                    node_values[node_idx] += vm;
                    node_counts[node_idx] += 1;
                }
            }
        }

        let result: Vec<f32> = node_values
            .iter()
            .zip(node_counts.iter())
            .map(|(&sum, &count)| {
                if count > 0 {
                    (sum / count as f64) as f32
                } else {
                    0.0
                }
            })
            .collect();

        let nonzero_count = result.iter().filter(|&&v| v > 0.0).count();
        let result_min = result.iter().cloned().fold(f32::INFINITY, f32::min);
        let result_max = result.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        web_sys::console::log_1(&format!(
            "[VM-Shell] Result: len={} nonzero={} range=[{:.2}, {:.2}]",
            result.len(), nonzero_count, result_min, result_max
        ).into());

        let js_array = js_sys::Float32Array::new_with_length(result.len() as u32);
        js_array.copy_from(&result);
        js_array
    }

    /// Get plastic strain as node-based values (for smooth contour rendering)
    pub fn get_plastic_strain(&self, state_index: usize) -> js_sys::Float32Array {
        let state = match self.states.get(state_index) {
            Some(s) => s,
            None => return js_sys::Float32Array::new_with_length(0),
        };

        let control = match self.control.as_ref() {
            Some(c) => c,
            None => return js_sys::Float32Array::new_with_length(0),
        };

        // Try shell elements first
        if let Some(ref shell_data) = state.shell_data {
            if !shell_data.is_empty() {
                let nel4 = control.nel4 as usize;
                let nv2d = control.nv2d as usize;

                if nel4 > 0 && nv2d > 0 && control.ioshl[1] != 0 {
                    let mut element_pstrain: Vec<f32> = Vec::with_capacity(nel4);

                    let values_per_ip = 6 * control.ioshl[0] as usize
                        + control.ioshl[1] as usize
                        + control.neips as usize;
                    let maxint = control.maxint.max(1) as usize;
                    let pstrain_offset = 6 * control.ioshl[0] as usize; // After stress

                    for elem_idx in 0..nel4 {
                        let base = elem_idx * nv2d;
                        let mut pstrain_sum = 0.0f32;
                        let mut count = 0;

                        for ip in 0..maxint {
                            let ip_start = base + ip * values_per_ip;
                            let pstrain_idx = ip_start + pstrain_offset;

                            if pstrain_idx < shell_data.len() {
                                pstrain_sum += shell_data[pstrain_idx];
                                count += 1;
                            }
                        }

                        let avg_pstrain = if count > 0 { pstrain_sum / count as f32 } else { 0.0 };
                        element_pstrain.push(avg_pstrain);
                    }

                    // Convert to node-based
                    let node_count = self.mesh.node_count();
                    let shell_elements: Vec<_> = self.mesh.elements.iter()
                        .filter(|e| matches!(e.element_type, ElementType::Shell3 | ElementType::Shell4))
                        .collect();

                    let mut node_values = vec![0.0f64; node_count];
                    let mut node_counts = vec![0u32; node_count];

                    for (elem_idx, elem) in shell_elements.iter().enumerate() {
                        if elem_idx >= element_pstrain.len() {
                            break;
                        }
                        let pstrain = element_pstrain[elem_idx] as f64;

                        for &node_idx in &elem.node_indices {
                            if node_idx < node_count {
                                node_values[node_idx] += pstrain;
                                node_counts[node_idx] += 1;
                            }
                        }
                    }

                    let result: Vec<f32> = node_values
                        .iter()
                        .zip(node_counts.iter())
                        .map(|(&sum, &count)| {
                            if count > 0 {
                                (sum / count as f64) as f32
                            } else {
                                0.0
                            }
                        })
                        .collect();

                    let js_array = js_sys::Float32Array::new_with_length(result.len() as u32);
                    js_array.copy_from(&result);
                    return js_array;
                }
            }
        }

        // Try solid elements
        if let Some(ref solid_data) = state.solid_data {
            if !solid_data.is_empty() {
                let nel8 = control.nel8.unsigned_abs() as usize;
                let nv3d = control.nv3d as usize;

                if nel8 > 0 && nv3d >= 7 {
                    let mut element_pstrain: Vec<f32> = Vec::with_capacity(nel8);

                    for elem_idx in 0..nel8 {
                        let base = elem_idx * nv3d;
                        // Plastic strain is at index 6 (after 6 stress components)
                        let pstrain = if base + 6 < solid_data.len() {
                            solid_data[base + 6]
                        } else {
                            0.0
                        };
                        element_pstrain.push(pstrain);
                    }

                    // Convert to node-based
                    let node_count = self.mesh.node_count();
                    let solid_elements: Vec<_> = self.mesh.elements.iter()
                        .filter(|e| e.node_indices.len() == 8)
                        .collect();

                    let mut node_values = vec![0.0f64; node_count];
                    let mut node_counts = vec![0u32; node_count];

                    for (elem_idx, elem) in solid_elements.iter().enumerate() {
                        if elem_idx >= element_pstrain.len() {
                            break;
                        }
                        let pstrain = element_pstrain[elem_idx] as f64;

                        for &node_idx in &elem.node_indices {
                            if node_idx < node_count {
                                node_values[node_idx] += pstrain;
                                node_counts[node_idx] += 1;
                            }
                        }
                    }

                    let result: Vec<f32> = node_values
                        .iter()
                        .zip(node_counts.iter())
                        .map(|(&sum, &count)| {
                            if count > 0 {
                                (sum / count as f64) as f32
                            } else {
                                0.0
                            }
                        })
                        .collect();

                    let js_array = js_sys::Float32Array::new_with_length(result.len() as u32);
                    js_array.copy_from(&result);
                    return js_array;
                }
            }
        }

        js_sys::Float32Array::new_with_length(0)
    }

    /// Get smoothed solid data at nodes
    pub fn get_smooth_solid_data(&self, state_index: usize) -> js_sys::Float32Array {
        if let Some(state) = self.states.get(state_index) {
            if let Some(ref solid_data) = state.solid_data {
                if solid_data.is_empty() {
                    return js_sys::Float32Array::new_with_length(0);
                }
                self.get_smooth_node_scalars(solid_data)
            } else {
                js_sys::Float32Array::new_with_length(0)
            }
        } else {
            js_sys::Float32Array::new_with_length(0)
        }
    }

    /// Export mesh to JSON format
    pub fn to_json(&self) -> Result<String, JsValue> {
        // Simplified JSON export
        let json = serde_json::json!({
            "nodes": self.mesh.node_count(),
            "elements": self.mesh.element_count(),
            "parts": self.mesh.part_count(),
            "states": self.states.len(),
        });

        serde_json::to_string(&json).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

/// Convert ElementType to u32 for JavaScript
fn element_type_to_u32(et: &ElementType) -> u32 {
    match et {
        ElementType::Solid8 => 0,
        ElementType::Solid4 => 1,
        ElementType::Solid6 => 2,
        ElementType::Shell4 => 3,
        ElementType::Shell3 => 4,
        ElementType::ThickShell8 => 5,
        ElementType::Beam2 => 6,
        ElementType::Discrete => 7,
        ElementType::Sph => 8,
    }
}

// ============================================================================
// Smooth Contour Helper Functions
// ============================================================================

/// Convert element-based scalar values to node-based values by averaging.
/// Simple equal-weight averaging implementation for WASM.
fn element_to_node_averaging_simple(
    element_values: &[f32],
    connectivity: &[u32],
    node_count: usize,
    nodes_per_element: usize,
) -> Vec<f32> {
    let element_count = element_values.len();

    // Validate input
    if connectivity.len() < element_count * nodes_per_element {
        return vec![0.0; node_count];
    }

    // Accumulate values and counts for each node
    let mut node_values = vec![0.0f64; node_count];
    let mut node_counts = vec![0u32; node_count];

    for (elem_idx, &elem_value) in element_values.iter().enumerate() {
        let start = elem_idx * nodes_per_element;
        let end = start + nodes_per_element;

        for &node_id in &connectivity[start..end] {
            let nid = node_id as usize;
            if nid < node_count {
                node_values[nid] += elem_value as f64;
                node_counts[nid] += 1;
            }
        }
    }

    // Compute averages
    node_values
        .iter()
        .zip(node_counts.iter())
        .map(|(&sum, &count)| {
            if count > 0 {
                (sum / count as f64) as f32
            } else {
                0.0
            }
        })
        .collect()
}

/// Calculate smooth normals by averaging face normals at each node.
fn calculate_smooth_normals_simple(
    connectivity: &[u32],
    nodes: &[f32],
    node_count: usize,
    nodes_per_element: usize,
) -> Vec<f32> {
    let element_count = connectivity.len() / nodes_per_element;

    // Accumulate normals
    let mut normals = vec![0.0f32; node_count * 3];

    for elem_idx in 0..element_count {
        let start = elem_idx * nodes_per_element;

        // Get node positions
        let node_ids: Vec<usize> = connectivity[start..start + nodes_per_element]
            .iter()
            .map(|&id| id as usize)
            .collect();

        // Calculate face normal
        let normal = calculate_face_normal_simple(&node_ids, nodes);

        // Add to all nodes of this element
        for &nid in &node_ids {
            if nid < node_count {
                normals[nid * 3] += normal[0];
                normals[nid * 3 + 1] += normal[1];
                normals[nid * 3 + 2] += normal[2];
            }
        }
    }

    // Normalize all normals
    for i in 0..node_count {
        let nx = normals[i * 3];
        let ny = normals[i * 3 + 1];
        let nz = normals[i * 3 + 2];
        let len = (nx * nx + ny * ny + nz * nz).sqrt();

        if len > 1e-10 {
            normals[i * 3] /= len;
            normals[i * 3 + 1] /= len;
            normals[i * 3 + 2] /= len;
        } else {
            // Default to up vector
            normals[i * 3] = 0.0;
            normals[i * 3 + 1] = 1.0;
            normals[i * 3 + 2] = 0.0;
        }
    }

    normals
}

/// Calculate face normal from node positions.
fn calculate_face_normal_simple(node_ids: &[usize], nodes: &[f32]) -> [f32; 3] {
    if node_ids.len() < 3 {
        return [0.0, 1.0, 0.0];
    }

    let get_pos = |idx: usize| -> [f32; 3] {
        let nid = node_ids[idx];
        [
            nodes.get(nid * 3).copied().unwrap_or(0.0),
            nodes.get(nid * 3 + 1).copied().unwrap_or(0.0),
            nodes.get(nid * 3 + 2).copied().unwrap_or(0.0),
        ]
    };

    let p0 = get_pos(0);
    let p1 = get_pos(1);
    let p2 = get_pos(2);

    // Edge vectors
    let v1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];

    // Cross product
    let cross = [
        v1[1] * v2[2] - v1[2] * v2[1],
        v1[2] * v2[0] - v1[0] * v2[2],
        v1[0] * v2[1] - v1[1] * v2[0],
    ];

    let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();

    if len > 1e-10 {
        [cross[0] / len, cross[1] / len, cross[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// Animation controller for JavaScript
#[wasm_bindgen]
pub struct AnimationControllerWasm {
    current_frame: usize,
    frame_count: usize,
    fps: f32,
    playing: bool,
    loop_enabled: bool,
}

#[wasm_bindgen]
impl AnimationControllerWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(frame_count: usize) -> Self {
        Self {
            current_frame: 0,
            frame_count,
            fps: 30.0,
            playing: false,
            loop_enabled: true,
        }
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.current_frame = 0;
    }

    pub fn next_frame(&mut self) {
        if self.current_frame < self.frame_count.saturating_sub(1) {
            self.current_frame += 1;
        } else if self.loop_enabled {
            self.current_frame = 0;
        }
    }

    pub fn prev_frame(&mut self) {
        if self.current_frame > 0 {
            self.current_frame -= 1;
        } else if self.loop_enabled {
            self.current_frame = self.frame_count.saturating_sub(1);
        }
    }

    pub fn set_frame(&mut self, frame: usize) {
        self.current_frame = frame.min(self.frame_count.saturating_sub(1));
    }

    #[wasm_bindgen(getter)]
    pub fn current_frame(&self) -> usize {
        self.current_frame
    }

    #[wasm_bindgen(getter)]
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    #[wasm_bindgen(getter)]
    pub fn fps(&self) -> f32 {
        self.fps
    }

    #[wasm_bindgen(setter)]
    pub fn set_fps(&mut self, fps: f32) {
        self.fps = fps.clamp(1.0, 120.0);
    }

    #[wasm_bindgen(getter)]
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    #[wasm_bindgen(getter)]
    pub fn loop_enabled(&self) -> bool {
        self.loop_enabled
    }

    #[wasm_bindgen(setter)]
    pub fn set_loop_enabled(&mut self, enabled: bool) {
        self.loop_enabled = enabled;
    }

    /// Get normalized position [0, 1]
    pub fn normalized_position(&self) -> f32 {
        if self.frame_count <= 1 {
            0.0
        } else {
            self.current_frame as f32 / (self.frame_count - 1) as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        let v = version();
        assert!(!v.is_empty());
    }

    #[test]
    fn test_mesh_info() {
        let info = MeshInfo {
            node_count: 100,
            element_count: 50,
            part_count: 5,
            solid_count: 30,
            shell_count: 20,
            beam_count: 0,
        };

        assert_eq!(info.node_count(), 100);
        assert_eq!(info.element_count(), 50);
        assert_eq!(info.part_count(), 5);
    }

    #[test]
    fn test_bounding_box() {
        let bb = BoundingBox {
            min_x: -1.0,
            min_y: -2.0,
            min_z: -3.0,
            max_x: 1.0,
            max_y: 2.0,
            max_z: 3.0,
        };

        let center = bb.center();
        assert_eq!(center, vec![0.0, 0.0, 0.0]);

        let size = bb.size();
        assert_eq!(size, vec![2.0, 4.0, 6.0]);
    }

    #[test]
    fn test_animation_controller() {
        let mut anim = AnimationControllerWasm::new(10);

        assert_eq!(anim.current_frame(), 0);
        assert_eq!(anim.frame_count(), 10);

        anim.next_frame();
        assert_eq!(anim.current_frame(), 1);

        anim.set_frame(5);
        assert_eq!(anim.current_frame(), 5);

        anim.set_frame(100);
        assert_eq!(anim.current_frame(), 9); // Clamped to max
    }
}
