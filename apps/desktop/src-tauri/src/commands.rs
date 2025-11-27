//! Tauri command handlers
//!
//! These commands are exposed to the frontend via Tauri's invoke API.

use koodyna_core::mesh::Mesh;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

use koodyna_parser::D3plotReader;

// ============================================================================
// State
// ============================================================================

/// Application state shared across commands
pub struct AppState {
    /// Current d3plot reader
    reader: Mutex<Option<D3plotReader>>,
    /// Cached mesh
    mesh: Mutex<Option<Mesh>>,
    /// Cached node coordinates
    nodes: Mutex<Option<Vec<f32>>>,
    /// Cached element connectivity
    elements: Mutex<Option<Vec<u32>>>,
    /// Cached element part IDs
    element_part_ids: Mutex<Option<Vec<u32>>>,
    /// Cached state displacements
    state_displacements: Mutex<Vec<Option<Vec<f32>>>>,
    /// Number of states
    state_count: Mutex<usize>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            reader: Mutex::new(None),
            mesh: Mutex::new(None),
            nodes: Mutex::new(None),
            elements: Mutex::new(None),
            element_part_ids: Mutex::new(None),
            state_displacements: Mutex::new(Vec::new()),
            state_count: Mutex::new(0),
        }
    }
}

// ============================================================================
// Types
// ============================================================================

/// Mesh information returned to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MeshInfo {
    pub node_count: usize,
    pub element_count: usize,
    pub part_count: usize,
    pub state_count: usize,
    pub title: String,
}

/// Part information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PartInfo {
    pub id: u32,
    pub name: String,
    pub element_count: usize,
    pub material_id: u32,
}

/// Bounding box
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

// ============================================================================
// Commands
// ============================================================================

/// Load a d3plot file
#[tauri::command]
pub async fn load_d3plot(file_path: String, state: State<'_, AppState>) -> Result<MeshInfo, String> {
    tracing::info!("Loading d3plot: {}", file_path);

    // Open the file
    let mut reader = D3plotReader::open(&file_path)
        .map_err(|e| format!("Failed to open d3plot: {}", e))?;

    // Read mesh (geometry)
    let mesh = reader
        .read_mesh()
        .map_err(|e| format!("Failed to read mesh: {}", e))?;

    // Read all states
    let states = reader
        .read_all_states()
        .map_err(|e| format!("Failed to read states: {}", e))?;

    let state_count = states.len();
    tracing::info!("Read {} states", state_count);

    // Extract counts
    let node_count = mesh.node_count();
    let element_count = mesh.element_count();
    let part_count = mesh.part_count();

    // Generate title from file path
    let title = std::path::Path::new(&file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("d3plot")
        .to_string();

    // Extract nodes (flattened x,y,z)
    let nodes: Vec<f32> = mesh
        .nodes
        .iter()
        .flat_map(|n| [n.position.x, n.position.y, n.position.z])
        .collect();

    // Extract elements (connectivity + part IDs)
    let mut elements: Vec<u32> = Vec::new();
    let mut element_part_ids: Vec<u32> = Vec::new();

    for elem in &mesh.elements {
        // Store first 4 nodes for visualization (quads/tris)
        let node_count = elem.node_indices.len().min(4);
        for i in 0..4 {
            if i < node_count {
                elements.push(elem.node_indices[i] as u32);
            } else {
                // Pad with last node for triangles
                elements.push(elem.node_indices[node_count - 1] as u32);
            }
        }
        element_part_ids.push(elem.part_id);
    }

    // Cache state displacements (already flat Vec<f32>)
    let mut displacements: Vec<Option<Vec<f32>>> = vec![None; state_count];
    for (i, s) in states.iter().enumerate() {
        if let Some(ref disp) = s.node_displacements {
            displacements[i] = Some(disp.clone());
        }
    }

    // Update state
    *state.reader.lock().map_err(|e| e.to_string())? = Some(reader);
    *state.mesh.lock().map_err(|e| e.to_string())? = Some(mesh);
    *state.nodes.lock().map_err(|e| e.to_string())? = Some(nodes);
    *state.elements.lock().map_err(|e| e.to_string())? = Some(elements);
    *state.element_part_ids.lock().map_err(|e| e.to_string())? = Some(element_part_ids);
    *state.state_displacements.lock().map_err(|e| e.to_string())? = displacements;
    *state.state_count.lock().map_err(|e| e.to_string())? = state_count;

    let info = MeshInfo {
        node_count,
        element_count,
        part_count,
        state_count,
        title,
    };

    tracing::info!(
        "Loaded: {} nodes, {} elements, {} parts, {} states",
        info.node_count,
        info.element_count,
        info.part_count,
        info.state_count
    );

    Ok(info)
}

/// Close the current file
#[tauri::command]
pub async fn close_file(state: State<'_, AppState>) -> Result<(), String> {
    *state.reader.lock().map_err(|e| e.to_string())? = None;
    *state.mesh.lock().map_err(|e| e.to_string())? = None;
    *state.nodes.lock().map_err(|e| e.to_string())? = None;
    *state.elements.lock().map_err(|e| e.to_string())? = None;
    *state.element_part_ids.lock().map_err(|e| e.to_string())? = None;
    *state.state_displacements.lock().map_err(|e| e.to_string())? = Vec::new();
    *state.state_count.lock().map_err(|e| e.to_string())? = 0;
    Ok(())
}

/// Get mesh information
#[tauri::command]
pub async fn get_mesh_info(state: State<'_, AppState>) -> Result<Option<MeshInfo>, String> {
    let mesh_guard = state.mesh.lock().map_err(|e| e.to_string())?;
    let state_count = *state.state_count.lock().map_err(|e| e.to_string())?;

    match mesh_guard.as_ref() {
        Some(mesh) => Ok(Some(MeshInfo {
            node_count: mesh.node_count(),
            element_count: mesh.element_count(),
            part_count: mesh.part_count(),
            state_count,
            title: "d3plot".to_string(),
        })),
        None => Ok(None),
    }
}

/// Get parts list
#[tauri::command]
pub async fn get_parts(state: State<'_, AppState>) -> Result<Vec<PartInfo>, String> {
    let mesh_guard = state.mesh.lock().map_err(|e| e.to_string())?;

    match mesh_guard.as_ref() {
        Some(mesh) => {
            let parts: Vec<PartInfo> = mesh
                .parts
                .iter()
                .map(|p| PartInfo {
                    id: p.id,
                    name: p.name.clone().unwrap_or_else(|| format!("Part {}", p.id)),
                    element_count: p.element_indices.len(),
                    material_id: p.material_id,
                })
                .collect();
            Ok(parts)
        }
        None => Ok(Vec::new()),
    }
}

/// Get node coordinates
#[tauri::command]
pub async fn get_nodes(state: State<'_, AppState>) -> Result<Vec<f32>, String> {
    let nodes_guard = state.nodes.lock().map_err(|e| e.to_string())?;
    Ok(nodes_guard.clone().unwrap_or_default())
}

/// Get element connectivity
#[tauri::command]
pub async fn get_elements(state: State<'_, AppState>) -> Result<Vec<u32>, String> {
    let elements_guard = state.elements.lock().map_err(|e| e.to_string())?;
    Ok(elements_guard.clone().unwrap_or_default())
}

/// Get element part IDs
#[tauri::command]
pub async fn get_element_part_ids(state: State<'_, AppState>) -> Result<Vec<u32>, String> {
    let ids_guard = state.element_part_ids.lock().map_err(|e| e.to_string())?;
    Ok(ids_guard.clone().unwrap_or_default())
}

/// Get state count
#[tauri::command]
pub async fn get_state_count(state: State<'_, AppState>) -> Result<usize, String> {
    let count = *state.state_count.lock().map_err(|e| e.to_string())?;
    Ok(count)
}

/// Get displacements for a state
#[tauri::command]
pub async fn get_displacements(
    state_index: usize,
    state: State<'_, AppState>,
) -> Result<Vec<f32>, String> {
    let displacements_guard = state.state_displacements.lock().map_err(|e| e.to_string())?;

    if state_index >= displacements_guard.len() {
        return Ok(Vec::new());
    }

    Ok(displacements_guard[state_index].clone().unwrap_or_default())
}

/// Get deformed node coordinates for a state
#[tauri::command]
pub async fn get_deformed_nodes(
    state_index: usize,
    state: State<'_, AppState>,
) -> Result<Vec<f32>, String> {
    let nodes_guard = state.nodes.lock().map_err(|e| e.to_string())?;
    let displacements_guard = state.state_displacements.lock().map_err(|e| e.to_string())?;

    let nodes = nodes_guard.as_ref().ok_or("No nodes loaded")?;

    if state_index >= displacements_guard.len() {
        return Ok(nodes.clone());
    }

    match &displacements_guard[state_index] {
        Some(displacements) => {
            if displacements.len() != nodes.len() {
                return Ok(nodes.clone());
            }
            let deformed: Vec<f32> = nodes
                .iter()
                .zip(displacements.iter())
                .map(|(n, d)| n + d)
                .collect();
            Ok(deformed)
        }
        None => Ok(nodes.clone()),
    }
}

/// Get Von Mises stress (placeholder - returns zeros)
#[tauri::command]
pub async fn get_von_mises_stress(
    _state_index: usize,
    state: State<'_, AppState>,
) -> Result<Vec<f32>, String> {
    let elements_guard = state.elements.lock().map_err(|e| e.to_string())?;
    let element_count = elements_guard.as_ref().map(|e| e.len() / 4).unwrap_or(0);

    // TODO: Implement actual Von Mises stress calculation from state data
    // For now, return placeholder data
    Ok(vec![0.0; element_count])
}

/// Get plastic strain (placeholder - returns zeros)
#[tauri::command]
pub async fn get_plastic_strain(
    _state_index: usize,
    state: State<'_, AppState>,
) -> Result<Vec<f32>, String> {
    let elements_guard = state.elements.lock().map_err(|e| e.to_string())?;
    let element_count = elements_guard.as_ref().map(|e| e.len() / 4).unwrap_or(0);

    // TODO: Implement actual plastic strain from state data
    Ok(vec![0.0; element_count])
}

/// Get bounding box
#[tauri::command]
pub async fn get_bounding_box(state: State<'_, AppState>) -> Result<BoundingBox, String> {
    let nodes_guard = state.nodes.lock().map_err(|e| e.to_string())?;

    let nodes = nodes_guard.as_ref().ok_or("No nodes loaded")?;

    if nodes.is_empty() {
        return Ok(BoundingBox {
            min: [0.0, 0.0, 0.0],
            max: [0.0, 0.0, 0.0],
        });
    }

    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];

    for chunk in nodes.chunks(3) {
        if chunk.len() == 3 {
            for i in 0..3 {
                min[i] = min[i].min(chunk[i]);
                max[i] = max[i].max(chunk[i]);
            }
        }
    }

    Ok(BoundingBox { min, max })
}

/// Get state time (placeholder)
#[tauri::command]
pub async fn get_state_time(state_index: usize, _state: State<'_, AppState>) -> Result<f32, String> {
    // TODO: Get actual state time from d3plot
    Ok(state_index as f32 * 0.001)
}

/// Export to OBJ (placeholder)
#[tauri::command]
pub async fn export_to_obj(
    file_path: String,
    state_index: Option<usize>,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Export to OBJ: {} (state: {:?})", file_path, state_index);
    // TODO: Implement OBJ export
    Err("OBJ export not yet implemented".to_string())
}

/// Export to STL (placeholder)
#[tauri::command]
pub async fn export_to_stl(
    file_path: String,
    state_index: Option<usize>,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Export to STL: {} (state: {:?})", file_path, state_index);
    // TODO: Implement STL export
    Err("STL export not yet implemented".to_string())
}

/// Export to CSV (placeholder)
#[tauri::command]
pub async fn export_to_csv(
    file_path: String,
    variable: String,
    state_index: usize,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!(
        "Export to CSV: {} (variable: {}, state: {})",
        file_path,
        variable,
        state_index
    );
    // TODO: Implement CSV export
    Err("CSV export not yet implemented".to_string())
}

/// Get the application version
#[tauri::command]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
