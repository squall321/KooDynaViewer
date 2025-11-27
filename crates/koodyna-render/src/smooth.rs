//! Smooth contour rendering module.
//!
//! Provides algorithms for converting element-based scalar data to node-based
//! data for smooth interpolation across element boundaries.

use std::collections::HashMap;

/// Result of node averaging operation.
#[derive(Debug, Clone)]
pub struct NodeAveragedData {
    /// Node-averaged scalar values (one per node).
    pub node_scalars: Vec<f32>,
    /// Node-averaged normals (flattened x,y,z triplets).
    pub node_normals: Vec<f32>,
    /// Minimum scalar value.
    pub min_value: f32,
    /// Maximum scalar value.
    pub max_value: f32,
}

/// Configuration for smooth contour rendering.
#[derive(Debug, Clone)]
pub struct SmoothContourConfig {
    /// Whether to average normals (for smooth shading).
    pub smooth_normals: bool,
    /// Whether to clamp outliers (values beyond N standard deviations).
    pub clamp_outliers: bool,
    /// Number of standard deviations for outlier clamping.
    pub outlier_sigma: f32,
    /// Weight function for averaging.
    pub weight_mode: WeightMode,
}

impl Default for SmoothContourConfig {
    fn default() -> Self {
        Self {
            smooth_normals: true,
            clamp_outliers: false,
            outlier_sigma: 3.0,
            weight_mode: WeightMode::Equal,
        }
    }
}

/// Weight mode for node averaging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeightMode {
    /// Equal weight for all contributing elements.
    Equal,
    /// Weight by element area (larger elements contribute more).
    AreaWeighted,
    /// Weight by inverse distance from element center to node.
    InverseDistance,
}

/// Convert element-based scalar values to node-based values by averaging.
///
/// This is the core algorithm for smooth contour rendering. It takes scalar
/// values that are constant per element (e.g., Von Mises stress) and converts
/// them to per-node values by averaging contributions from all elements that
/// share each node.
///
/// # Arguments
///
/// * `element_values` - Scalar value for each element.
/// * `connectivity` - Element-node connectivity (flattened, 4 nodes per element for quads).
/// * `node_count` - Total number of nodes in the mesh.
/// * `nodes_per_element` - Number of nodes per element (3 for triangles, 4 for quads).
///
/// # Returns
///
/// A vector of scalar values, one per node.
pub fn element_to_node_averaging(
    element_values: &[f32],
    connectivity: &[u32],
    node_count: usize,
    nodes_per_element: usize,
) -> Vec<f32> {
    let element_count = element_values.len();

    // Validate input
    if connectivity.len() < element_count * nodes_per_element {
        tracing::warn!(
            "Connectivity array too small: expected {}, got {}",
            element_count * nodes_per_element,
            connectivity.len()
        );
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

/// Convert element-based scalar values to node-based with area weighting.
///
/// Elements with larger areas contribute proportionally more to the average.
pub fn element_to_node_averaging_weighted(
    element_values: &[f32],
    connectivity: &[u32],
    nodes: &[f32], // Flattened x,y,z coordinates
    node_count: usize,
    nodes_per_element: usize,
) -> Vec<f32> {
    let element_count = element_values.len();

    let mut node_values = vec![0.0f64; node_count];
    let mut node_weights = vec![0.0f64; node_count];

    for (elem_idx, &elem_value) in element_values.iter().enumerate() {
        let start = elem_idx * nodes_per_element;
        let end = start + nodes_per_element;

        // Calculate element area (approximate for quads)
        let area = calculate_element_area(&connectivity[start..end], nodes, nodes_per_element);
        let weight = area.max(1e-10) as f64; // Avoid zero weight

        for &node_id in &connectivity[start..end] {
            let nid = node_id as usize;
            if nid < node_count {
                node_values[nid] += elem_value as f64 * weight;
                node_weights[nid] += weight;
            }
        }
    }

    // Compute weighted averages
    node_values
        .iter()
        .zip(node_weights.iter())
        .map(|(&sum, &weight)| {
            if weight > 0.0 {
                (sum / weight) as f32
            } else {
                0.0
            }
        })
        .collect()
}

/// Calculate smooth normals by averaging face normals at each node.
///
/// # Arguments
///
/// * `connectivity` - Element-node connectivity (flattened).
/// * `nodes` - Node coordinates (flattened x,y,z triplets).
/// * `node_count` - Total number of nodes.
/// * `nodes_per_element` - Nodes per element (3 or 4).
///
/// # Returns
///
/// Flattened normal vectors (x,y,z per node).
pub fn calculate_smooth_normals(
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
        let normal = calculate_face_normal(&node_ids, nodes);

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

/// Perform complete node averaging for smooth contour rendering.
pub fn compute_smooth_contour_data(
    element_values: &[f32],
    connectivity: &[u32],
    nodes: &[f32],
    node_count: usize,
    nodes_per_element: usize,
    config: &SmoothContourConfig,
) -> NodeAveragedData {
    // Compute node-averaged scalars
    let mut node_scalars = match config.weight_mode {
        WeightMode::Equal => {
            element_to_node_averaging(element_values, connectivity, node_count, nodes_per_element)
        }
        WeightMode::AreaWeighted => element_to_node_averaging_weighted(
            element_values,
            connectivity,
            nodes,
            node_count,
            nodes_per_element,
        ),
        WeightMode::InverseDistance => {
            // TODO: Implement inverse distance weighting
            element_to_node_averaging(element_values, connectivity, node_count, nodes_per_element)
        }
    };

    // Compute min/max
    let (mut min_value, mut max_value) = compute_min_max(&node_scalars);

    // Optionally clamp outliers
    if config.clamp_outliers {
        let (mean, std_dev) = compute_mean_std(&node_scalars);
        let lower = mean - config.outlier_sigma * std_dev;
        let upper = mean + config.outlier_sigma * std_dev;

        for v in &mut node_scalars {
            *v = v.clamp(lower, upper);
        }

        min_value = lower;
        max_value = upper;
    }

    // Compute smooth normals if requested
    let node_normals = if config.smooth_normals {
        calculate_smooth_normals(connectivity, nodes, node_count, nodes_per_element)
    } else {
        vec![0.0; node_count * 3]
    };

    NodeAveragedData {
        node_scalars,
        node_normals,
        min_value,
        max_value,
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

fn calculate_element_area(node_ids: &[u32], nodes: &[f32], nodes_per_element: usize) -> f32 {
    if nodes_per_element < 3 {
        return 1.0;
    }

    // Get first three node positions
    let get_pos = |idx: usize| -> [f32; 3] {
        let nid = node_ids[idx] as usize;
        [
            nodes.get(nid * 3).copied().unwrap_or(0.0),
            nodes.get(nid * 3 + 1).copied().unwrap_or(0.0),
            nodes.get(nid * 3 + 2).copied().unwrap_or(0.0),
        ]
    };

    let p0 = get_pos(0);
    let p1 = get_pos(1);
    let p2 = get_pos(2);

    // Calculate area using cross product
    let v1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];

    let cross = [
        v1[1] * v2[2] - v1[2] * v2[1],
        v1[2] * v2[0] - v1[0] * v2[2],
        v1[0] * v2[1] - v1[1] * v2[0],
    ];

    let area = 0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();

    // For quads, add the second triangle
    if nodes_per_element == 4 {
        let p3 = get_pos(3);
        let v3 = [p3[0] - p0[0], p3[1] - p0[1], p3[2] - p0[2]];

        let cross2 = [
            v2[1] * v3[2] - v2[2] * v3[1],
            v2[2] * v3[0] - v2[0] * v3[2],
            v2[0] * v3[1] - v2[1] * v3[0],
        ];

        area + 0.5 * (cross2[0] * cross2[0] + cross2[1] * cross2[1] + cross2[2] * cross2[2]).sqrt()
    } else {
        area
    }
}

fn calculate_face_normal(node_ids: &[usize], nodes: &[f32]) -> [f32; 3] {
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

    let v1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];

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

fn compute_min_max(values: &[f32]) -> (f32, f32) {
    let mut min = f32::MAX;
    let mut max = f32::MIN;

    for &v in values {
        if v.is_finite() {
            min = min.min(v);
            max = max.max(v);
        }
    }

    if min > max {
        (0.0, 1.0)
    } else {
        (min, max)
    }
}

fn compute_mean_std(values: &[f32]) -> (f32, f32) {
    let count = values.len() as f64;
    if count == 0.0 {
        return (0.0, 1.0);
    }

    let sum: f64 = values.iter().filter(|v| v.is_finite()).map(|&v| v as f64).sum();
    let mean = sum / count;

    let variance: f64 = values
        .iter()
        .filter(|v| v.is_finite())
        .map(|&v| {
            let diff = v as f64 - mean;
            diff * diff
        })
        .sum::<f64>()
        / count;

    (mean as f32, variance.sqrt() as f32)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_to_node_averaging_simple() {
        // Two triangles sharing an edge
        // Triangle 0: nodes 0, 1, 2 -> value 1.0
        // Triangle 1: nodes 1, 2, 3 -> value 3.0
        let element_values = vec![1.0, 3.0];
        let connectivity = vec![0, 1, 2, 1, 2, 3];
        let node_count = 4;
        let nodes_per_element = 3;

        let result =
            element_to_node_averaging(&element_values, &connectivity, node_count, nodes_per_element);

        assert_eq!(result.len(), 4);
        assert!((result[0] - 1.0).abs() < 1e-6); // Only in triangle 0
        assert!((result[1] - 2.0).abs() < 1e-6); // Average of 1.0 and 3.0
        assert!((result[2] - 2.0).abs() < 1e-6); // Average of 1.0 and 3.0
        assert!((result[3] - 3.0).abs() < 1e-6); // Only in triangle 1
    }

    #[test]
    fn test_element_to_node_averaging_quad() {
        // Single quad: nodes 0, 1, 2, 3 -> value 4.0
        let element_values = vec![4.0];
        let connectivity = vec![0, 1, 2, 3];
        let node_count = 4;
        let nodes_per_element = 4;

        let result =
            element_to_node_averaging(&element_values, &connectivity, node_count, nodes_per_element);

        assert_eq!(result.len(), 4);
        for v in &result {
            assert!((v - 4.0).abs() < 1e-6);
        }
    }

    #[test]
    fn test_smooth_normals() {
        // Single triangle in XY plane
        let nodes = vec![
            0.0, 0.0, 0.0, // Node 0
            1.0, 0.0, 0.0, // Node 1
            0.0, 1.0, 0.0, // Node 2
        ];
        let connectivity = vec![0, 1, 2];
        let node_count = 3;
        let nodes_per_element = 3;

        let normals = calculate_smooth_normals(&connectivity, &nodes, node_count, nodes_per_element);

        assert_eq!(normals.len(), 9);

        // All normals should point in +Z direction
        for i in 0..3 {
            assert!((normals[i * 3] - 0.0).abs() < 1e-6); // nx = 0
            assert!((normals[i * 3 + 1] - 0.0).abs() < 1e-6); // ny = 0
            assert!((normals[i * 3 + 2] - 1.0).abs() < 1e-6); // nz = 1
        }
    }

    #[test]
    fn test_compute_min_max() {
        let values = vec![1.0, 5.0, 3.0, 2.0, 4.0];
        let (min, max) = compute_min_max(&values);

        assert!((min - 1.0).abs() < 1e-6);
        assert!((max - 5.0).abs() < 1e-6);
    }
}
