use koodyna_parser::d3plot::D3plotReader;

fn main() {
    let path = std::env::args().nth(1).expect("Usage: test_d3plot <path>");

    println!("Opening: {}", path);

    match D3plotReader::open(&path) {
        Ok(mut reader) => {
            let numnp = reader.control().numnp as usize;
            println!("NUMNP: {}", numnp);

            // Read mesh first
            let mesh = match reader.read_mesh() {
                Ok(m) => {
                    println!("Mesh nodes: {}, elements: {}", m.node_count(), m.element_count());
                    m
                }
                Err(e) => {
                    eprintln!("Failed to read mesh: {}", e);
                    return;
                }
            };

            // Simulate get_elements() triangulation and check indices
            println!("\n=== Triangulated element check ===");
            let max_node_idx = mesh.node_count();
            let mut tri_indices: Vec<u32> = Vec::new();
            let mut tet_count = 0;
            let mut hex_count = 0;
            let mut other_count = 0;

            for elem in &mesh.elements {
                let nodes = &elem.node_indices;
                match nodes.len() {
                    3 => {
                        tri_indices.push(nodes[0] as u32);
                        tri_indices.push(nodes[1] as u32);
                        tri_indices.push(nodes[2] as u32);
                    }
                    4 => {
                        tri_indices.push(nodes[0] as u32);
                        tri_indices.push(nodes[1] as u32);
                        tri_indices.push(nodes[2] as u32);
                        tri_indices.push(nodes[0] as u32);
                        tri_indices.push(nodes[2] as u32);
                        tri_indices.push(nodes[3] as u32);
                    }
                    8 => {
                        let is_tet = nodes[4] == nodes[3] &&
                                     nodes[5] == nodes[3] &&
                                     nodes[6] == nodes[3] &&
                                     nodes[7] == nodes[3];
                        if is_tet {
                            tet_count += 1;
                            // Tet faces
                            tri_indices.push(nodes[0] as u32);
                            tri_indices.push(nodes[2] as u32);
                            tri_indices.push(nodes[1] as u32);
                            tri_indices.push(nodes[0] as u32);
                            tri_indices.push(nodes[1] as u32);
                            tri_indices.push(nodes[3] as u32);
                            tri_indices.push(nodes[1] as u32);
                            tri_indices.push(nodes[2] as u32);
                            tri_indices.push(nodes[3] as u32);
                            tri_indices.push(nodes[0] as u32);
                            tri_indices.push(nodes[3] as u32);
                            tri_indices.push(nodes[2] as u32);
                        } else {
                            // Count unique nodes
                            let mut unique: Vec<usize> = Vec::new();
                            for &n in nodes {
                                if !unique.contains(&n) {
                                    unique.push(n);
                                }
                            }
                            if unique.len() == 8 {
                                hex_count += 1;
                                // Full hex faces
                                let faces = [(0,3,2,1), (4,5,6,7), (0,1,5,4), (2,3,7,6), (0,4,7,3), (1,2,6,5)];
                                for (a,b,c,d) in faces {
                                    tri_indices.push(nodes[a] as u32);
                                    tri_indices.push(nodes[b] as u32);
                                    tri_indices.push(nodes[c] as u32);
                                    tri_indices.push(nodes[a] as u32);
                                    tri_indices.push(nodes[c] as u32);
                                    tri_indices.push(nodes[d] as u32);
                                }
                            } else {
                                other_count += 1;
                                // Fan triangulation
                                for i in 1..unique.len()-1 {
                                    tri_indices.push(unique[0] as u32);
                                    tri_indices.push(unique[i] as u32);
                                    tri_indices.push(unique[i+1] as u32);
                                }
                            }
                        }
                    }
                    _ => {
                        other_count += 1;
                        for i in 1..nodes.len().saturating_sub(1) {
                            tri_indices.push(nodes[0] as u32);
                            tri_indices.push(nodes[i] as u32);
                            tri_indices.push(nodes[i+1] as u32);
                        }
                    }
                }
            }

            println!("Element types: tet={}, hex={}, other={}", tet_count, hex_count, other_count);
            println!("Total triangles: {}", tri_indices.len() / 3);

            // Check for out-of-bounds
            let max_idx = tri_indices.iter().cloned().max().unwrap_or(0);
            println!("Max triangle index: {}, max node idx: {}", max_idx, max_node_idx);

            let oob_count = tri_indices.iter().filter(|&&idx| idx as usize >= max_node_idx).count();
            if oob_count > 0 {
                println!("ERROR: {} out-of-bounds indices!", oob_count);
            } else {
                println!("OK: All indices within bounds");
            }

            // Check element node indices
            println!("\n=== Element node index check ===");
            let max_node_idx = mesh.node_count();
            let mut out_of_bounds = 0;
            for (i, elem) in mesh.elements.iter().enumerate() {
                for &idx in &elem.node_indices {
                    if idx >= max_node_idx {
                        if out_of_bounds < 10 {
                            println!("Element {} has out-of-bounds node index: {} (max: {})", i, idx, max_node_idx);
                        }
                        out_of_bounds += 1;
                    }
                }
            }
            println!("Total out-of-bounds indices: {}", out_of_bounds);

            // Show first 5 elements
            println!("\nFirst 5 elements:");
            for (i, elem) in mesh.elements.iter().take(5).enumerate() {
                println!("  Element {}: type={:?}, nodes={:?}", i, elem.element_type, elem.node_indices);
            }

            // Read all states
            let states = match reader.read_all_states() {
                Ok(s) => {
                    println!("Total states: {}", s.len());
                    s
                }
                Err(e) => {
                    eprintln!("Failed to read states: {}", e);
                    return;
                }
            };

            // Compare geometry nodes with state data for multiple steps
            println!("\n=== Step-by-step coordinate comparison ===");
            println!("Geometry node 0: ({:.4}, {:.4}, {:.4})",
                mesh.nodes[0].position.x,
                mesh.nodes[0].position.y,
                mesh.nodes[0].position.z);

            // Check steps around file boundary (0-20) and every 100th step
            let mut check_steps: Vec<usize> = (0..25).collect();  // 0-24 to catch boundary
            check_steps.extend((0..states.len()).step_by(100));
            check_steps.push(states.len().saturating_sub(1));
            check_steps.sort();
            check_steps.dedup();

            for &step in &check_steps {
                if step >= states.len() {
                    continue;
                }

                let state = &states[step];
                if let Some(ref positions) = state.node_displacements {
                    let len = positions.len();
                    let expected = numnp * 3;

                    // Check for length mismatch
                    let len_ok = if len == expected { "OK" } else { "MISMATCH!" };

                    // Check first node coordinates
                    let (x, y, z) = if len >= 3 {
                        (positions[0], positions[1], positions[2])
                    } else {
                        (0.0, 0.0, 0.0)
                    };

                    // Check for outliers (values way outside expected range)
                    let min = positions.iter().cloned().fold(f32::INFINITY, f32::min);
                    let max = positions.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

                    // Count NaN/Inf
                    let nan_count = positions.iter().filter(|v| v.is_nan()).count();
                    let inf_count = positions.iter().filter(|v| v.is_infinite()).count();

                    println!("\nStep {:4} (t={:.6}):", step, state.time);
                    println!("  Length: {} (expected {}) {}", len, expected, len_ok);
                    println!("  Node 0: ({:.4}, {:.4}, {:.4})", x, y, z);
                    println!("  Range: [{:.2}, {:.2}]", min, max);
                    if nan_count > 0 || inf_count > 0 {
                        println!("  WARNING: NaN={}, Inf={}", nan_count, inf_count);
                    }

                    // Check for suspicious values (> 10x the mesh range)
                    let mesh_range = 500.0; // approximate model size
                    if min < -mesh_range * 10.0 || max > mesh_range * 10.0 {
                        println!("  WARNING: Values outside expected range!");
                    }
                } else {
                    println!("\nStep {:4}: NO DISPLACEMENT DATA", step);
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to open d3plot: {}", e);
        }
    }
}
