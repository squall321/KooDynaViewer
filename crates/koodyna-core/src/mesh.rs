//! Mesh data structures
//!
//! Provides core mesh representation including nodes, elements, and parts.
//! Based on LS-DYNA d3plot mesh structure.

use crate::types::{BoundingBox, ElementId, MaterialId, NodeId, PartId, Position};
use serde::{Deserialize, Serialize};

/// Node data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    /// Node ID (1-indexed, from LS-DYNA)
    pub id: NodeId,
    /// Initial position
    pub position: Position,
}

impl Node {
    pub fn new(id: NodeId, position: Position) -> Self {
        Self { id, position }
    }
}

/// Element type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementType {
    /// 8-node solid (hexahedron)
    Solid8,
    /// 4-node solid (tetrahedron)
    Solid4,
    /// 6-node solid (pentahedron/wedge)
    Solid6,
    /// 4-node shell (quadrilateral)
    Shell4,
    /// 3-node shell (triangle)
    Shell3,
    /// 8-node thick shell
    ThickShell8,
    /// 2-node beam
    Beam2,
    /// Discrete element
    Discrete,
    /// SPH particle
    Sph,
}

impl ElementType {
    /// Get the number of nodes for this element type
    pub fn node_count(&self) -> usize {
        match self {
            ElementType::Solid8 => 8,
            ElementType::Solid4 => 4,
            ElementType::Solid6 => 6,
            ElementType::Shell4 => 4,
            ElementType::Shell3 => 3,
            ElementType::ThickShell8 => 8,
            ElementType::Beam2 => 2,
            ElementType::Discrete => 2,
            ElementType::Sph => 1,
        }
    }

    /// Check if this is a solid element
    pub fn is_solid(&self) -> bool {
        matches!(
            self,
            ElementType::Solid8 | ElementType::Solid4 | ElementType::Solid6
        )
    }

    /// Check if this is a shell element
    pub fn is_shell(&self) -> bool {
        matches!(
            self,
            ElementType::Shell4 | ElementType::Shell3 | ElementType::ThickShell8
        )
    }

    /// Check if this is a beam element
    pub fn is_beam(&self) -> bool {
        matches!(self, ElementType::Beam2)
    }
}

/// Element data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Element {
    /// Element ID (1-indexed, from LS-DYNA)
    pub id: ElementId,
    /// Element type
    pub element_type: ElementType,
    /// Part ID this element belongs to
    pub part_id: PartId,
    /// Material ID
    pub material_id: MaterialId,
    /// Node connectivity (indices into mesh.nodes, 0-indexed)
    pub node_indices: Vec<usize>,
}

impl Element {
    pub fn new(
        id: ElementId,
        element_type: ElementType,
        part_id: PartId,
        material_id: MaterialId,
        node_indices: Vec<usize>,
    ) -> Self {
        Self {
            id,
            element_type,
            part_id,
            material_id,
            node_indices,
        }
    }

    /// Get the number of nodes in this element
    pub fn node_count(&self) -> usize {
        self.node_indices.len()
    }
}

/// Part data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    /// Part ID (1-indexed, from LS-DYNA)
    pub id: PartId,
    /// Part name/title (if available)
    pub name: Option<String>,
    /// Material ID
    pub material_id: MaterialId,
    /// Element indices belonging to this part (indices into mesh.elements)
    pub element_indices: Vec<usize>,
    /// Is this part visible?
    pub visible: bool,
}

impl Part {
    pub fn new(id: PartId, material_id: MaterialId) -> Self {
        Self {
            id,
            name: None,
            material_id,
            element_indices: Vec::new(),
            visible: true,
        }
    }

    /// Get the number of elements in this part
    pub fn element_count(&self) -> usize {
        self.element_indices.len()
    }
}

/// Complete mesh structure
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mesh {
    /// All nodes
    pub nodes: Vec<Node>,
    /// All elements
    pub elements: Vec<Element>,
    /// All parts
    pub parts: Vec<Part>,
    /// Cached bounding box
    bounding_box: Option<BoundingBox>,
}

impl Mesh {
    /// Create a new empty mesh
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a mesh with pre-allocated capacity
    pub fn with_capacity(nodes: usize, elements: usize, parts: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(nodes),
            elements: Vec::with_capacity(elements),
            parts: Vec::with_capacity(parts),
            bounding_box: None,
        }
    }

    /// Get the number of nodes
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Get the number of elements
    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    /// Get the number of parts
    pub fn part_count(&self) -> usize {
        self.parts.len()
    }

    /// Add a node to the mesh
    pub fn add_node(&mut self, node: Node) {
        self.nodes.push(node);
        self.bounding_box = None; // Invalidate cache
    }

    /// Add an element to the mesh
    pub fn add_element(&mut self, element: Element) {
        self.elements.push(element);
    }

    /// Add a part to the mesh
    pub fn add_part(&mut self, part: Part) {
        self.parts.push(part);
    }

    /// Get the bounding box of all nodes
    pub fn bounding_box(&mut self) -> Option<BoundingBox> {
        if self.bounding_box.is_none() && !self.nodes.is_empty() {
            self.bounding_box =
                BoundingBox::from_positions(self.nodes.iter().map(|n| n.position));
        }
        self.bounding_box
    }

    /// Get node by index (0-indexed)
    pub fn get_node(&self, index: usize) -> Option<&Node> {
        self.nodes.get(index)
    }

    /// Get element by index (0-indexed)
    pub fn get_element(&self, index: usize) -> Option<&Element> {
        self.elements.get(index)
    }

    /// Get part by index (0-indexed)
    pub fn get_part(&self, index: usize) -> Option<&Part> {
        self.parts.get(index)
    }

    /// Find node index by ID (1-indexed)
    pub fn find_node_by_id(&self, id: NodeId) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    /// Find element index by ID (1-indexed)
    pub fn find_element_by_id(&self, id: ElementId) -> Option<usize> {
        self.elements.iter().position(|e| e.id == id)
    }

    /// Find part index by ID (1-indexed)
    pub fn find_part_by_id(&self, id: PartId) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }

    /// Get elements of a specific type
    pub fn elements_by_type(&self, element_type: ElementType) -> impl Iterator<Item = &Element> {
        self.elements
            .iter()
            .filter(move |e| e.element_type == element_type)
    }

    /// Get element counts by type
    pub fn element_count_by_type(&self) -> ElementCounts {
        let mut counts = ElementCounts::default();
        for element in &self.elements {
            match element.element_type {
                ElementType::Solid8 | ElementType::Solid4 | ElementType::Solid6 => {
                    counts.solids += 1
                }
                ElementType::Shell4 | ElementType::Shell3 => counts.shells += 1,
                ElementType::ThickShell8 => counts.thick_shells += 1,
                ElementType::Beam2 => counts.beams += 1,
                ElementType::Discrete => counts.discretes += 1,
                ElementType::Sph => counts.sph += 1,
            }
        }
        counts
    }

    /// Update part element indices after all elements have been added
    pub fn update_part_indices(&mut self) {
        // Clear existing indices
        for part in &mut self.parts {
            part.element_indices.clear();
        }

        // Build part ID to index map
        let part_id_to_idx: std::collections::HashMap<PartId, usize> = self
            .parts
            .iter()
            .enumerate()
            .map(|(idx, p)| (p.id, idx))
            .collect();

        // Assign elements to parts
        for (elem_idx, element) in self.elements.iter().enumerate() {
            if let Some(&part_idx) = part_id_to_idx.get(&element.part_id) {
                self.parts[part_idx].element_indices.push(elem_idx);
            }
        }
    }
}

/// Element count summary by type
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ElementCounts {
    pub solids: usize,
    pub shells: usize,
    pub thick_shells: usize,
    pub beams: usize,
    pub discretes: usize,
    pub sph: usize,
}

impl ElementCounts {
    pub fn total(&self) -> usize {
        self.solids + self.shells + self.thick_shells + self.beams + self.discretes + self.sph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_element_type_node_count() {
        assert_eq!(ElementType::Solid8.node_count(), 8);
        assert_eq!(ElementType::Solid4.node_count(), 4);
        assert_eq!(ElementType::Solid6.node_count(), 6);
        assert_eq!(ElementType::Shell4.node_count(), 4);
        assert_eq!(ElementType::Shell3.node_count(), 3);
        assert_eq!(ElementType::ThickShell8.node_count(), 8);
        assert_eq!(ElementType::Beam2.node_count(), 2);
        assert_eq!(ElementType::Discrete.node_count(), 2);
        assert_eq!(ElementType::Sph.node_count(), 1);
    }

    #[test]
    fn test_element_type_is_solid() {
        assert!(ElementType::Solid8.is_solid());
        assert!(ElementType::Solid4.is_solid());
        assert!(ElementType::Solid6.is_solid());
        assert!(!ElementType::Shell4.is_solid());
        assert!(!ElementType::Beam2.is_solid());
    }

    #[test]
    fn test_element_type_is_shell() {
        assert!(ElementType::Shell4.is_shell());
        assert!(ElementType::Shell3.is_shell());
        assert!(ElementType::ThickShell8.is_shell());
        assert!(!ElementType::Solid8.is_shell());
        assert!(!ElementType::Beam2.is_shell());
    }

    #[test]
    fn test_element_type_is_beam() {
        assert!(ElementType::Beam2.is_beam());
        assert!(!ElementType::Shell4.is_beam());
        assert!(!ElementType::Solid8.is_beam());
    }

    #[test]
    fn test_node_creation() {
        let node = Node::new(42, Position::new(1.0, 2.0, 3.0));
        assert_eq!(node.id, 42);
        assert_eq!(node.position.x, 1.0);
        assert_eq!(node.position.y, 2.0);
        assert_eq!(node.position.z, 3.0);
    }

    #[test]
    fn test_element_creation() {
        let element = Element::new(
            1,
            ElementType::Shell4,
            10,
            20,
            vec![0, 1, 2, 3],
        );
        assert_eq!(element.id, 1);
        assert_eq!(element.element_type, ElementType::Shell4);
        assert_eq!(element.part_id, 10);
        assert_eq!(element.material_id, 20);
        assert_eq!(element.node_count(), 4);
    }

    #[test]
    fn test_part_creation() {
        let mut part = Part::new(5, 10);
        assert_eq!(part.id, 5);
        assert_eq!(part.material_id, 10);
        assert!(part.name.is_none());
        assert!(part.visible);
        assert_eq!(part.element_count(), 0);

        part.element_indices.push(0);
        part.element_indices.push(1);
        assert_eq!(part.element_count(), 2);
    }

    #[test]
    fn test_mesh_operations() {
        let mut mesh = Mesh::new();

        mesh.add_node(Node::new(1, Position::new(0.0, 0.0, 0.0)));
        mesh.add_node(Node::new(2, Position::new(1.0, 0.0, 0.0)));
        mesh.add_node(Node::new(3, Position::new(1.0, 1.0, 0.0)));
        mesh.add_node(Node::new(4, Position::new(0.0, 1.0, 0.0)));

        assert_eq!(mesh.node_count(), 4);

        mesh.add_element(Element::new(
            1,
            ElementType::Shell4,
            1,
            1,
            vec![0, 1, 2, 3],
        ));
        assert_eq!(mesh.element_count(), 1);

        let bbox = mesh.bounding_box().unwrap();
        assert_eq!(bbox.min.x, 0.0);
        assert_eq!(bbox.max.x, 1.0);
    }

    #[test]
    fn test_mesh_with_capacity() {
        let mesh = Mesh::with_capacity(100, 50, 10);
        assert_eq!(mesh.node_count(), 0);
        assert_eq!(mesh.element_count(), 0);
        assert_eq!(mesh.part_count(), 0);
    }

    #[test]
    fn test_mesh_find_by_id() {
        let mut mesh = Mesh::new();

        mesh.add_node(Node::new(10, Position::new(0.0, 0.0, 0.0)));
        mesh.add_node(Node::new(20, Position::new(1.0, 0.0, 0.0)));

        mesh.add_element(Element::new(100, ElementType::Beam2, 1, 1, vec![0, 1]));

        mesh.add_part(Part::new(1, 1));

        // Find by ID
        assert_eq!(mesh.find_node_by_id(10), Some(0));
        assert_eq!(mesh.find_node_by_id(20), Some(1));
        assert_eq!(mesh.find_node_by_id(30), None);

        assert_eq!(mesh.find_element_by_id(100), Some(0));
        assert_eq!(mesh.find_element_by_id(200), None);

        assert_eq!(mesh.find_part_by_id(1), Some(0));
        assert_eq!(mesh.find_part_by_id(2), None);
    }

    #[test]
    fn test_mesh_get_by_index() {
        let mut mesh = Mesh::new();

        mesh.add_node(Node::new(1, Position::new(0.0, 0.0, 0.0)));
        mesh.add_element(Element::new(1, ElementType::Sph, 1, 1, vec![0]));
        mesh.add_part(Part::new(1, 1));

        assert!(mesh.get_node(0).is_some());
        assert!(mesh.get_node(1).is_none());

        assert!(mesh.get_element(0).is_some());
        assert!(mesh.get_element(1).is_none());

        assert!(mesh.get_part(0).is_some());
        assert!(mesh.get_part(1).is_none());
    }

    #[test]
    fn test_mesh_elements_by_type() {
        let mut mesh = Mesh::new();

        // Add nodes
        for i in 0..8 {
            mesh.add_node(Node::new(i + 1, Position::new(i as f32, 0.0, 0.0)));
        }

        // Add elements of different types
        mesh.add_element(Element::new(1, ElementType::Shell4, 1, 1, vec![0, 1, 2, 3]));
        mesh.add_element(Element::new(2, ElementType::Shell4, 1, 1, vec![4, 5, 6, 7]));
        mesh.add_element(Element::new(3, ElementType::Beam2, 1, 1, vec![0, 1]));

        let shells: Vec<_> = mesh.elements_by_type(ElementType::Shell4).collect();
        assert_eq!(shells.len(), 2);

        let beams: Vec<_> = mesh.elements_by_type(ElementType::Beam2).collect();
        assert_eq!(beams.len(), 1);

        let solids: Vec<_> = mesh.elements_by_type(ElementType::Solid8).collect();
        assert_eq!(solids.len(), 0);
    }

    #[test]
    fn test_mesh_element_count_by_type() {
        let mut mesh = Mesh::new();

        for i in 0..8 {
            mesh.add_node(Node::new(i + 1, Position::new(0.0, 0.0, 0.0)));
        }

        mesh.add_element(Element::new(1, ElementType::Solid8, 1, 1, vec![0, 1, 2, 3, 4, 5, 6, 7]));
        mesh.add_element(Element::new(2, ElementType::Shell4, 1, 1, vec![0, 1, 2, 3]));
        mesh.add_element(Element::new(3, ElementType::Shell3, 1, 1, vec![0, 1, 2]));
        mesh.add_element(Element::new(4, ElementType::Beam2, 1, 1, vec![0, 1]));

        let counts = mesh.element_count_by_type();
        assert_eq!(counts.solids, 1);
        assert_eq!(counts.shells, 2);
        assert_eq!(counts.beams, 1);
        assert_eq!(counts.total(), 4);
    }

    #[test]
    fn test_mesh_update_part_indices() {
        let mut mesh = Mesh::new();

        for i in 0..4 {
            mesh.add_node(Node::new(i + 1, Position::new(0.0, 0.0, 0.0)));
        }

        // Add elements with different part IDs
        mesh.add_element(Element::new(1, ElementType::Shell3, 1, 1, vec![0, 1, 2]));
        mesh.add_element(Element::new(2, ElementType::Shell3, 2, 2, vec![1, 2, 3]));
        mesh.add_element(Element::new(3, ElementType::Shell3, 1, 1, vec![0, 2, 3]));

        // Add parts
        mesh.add_part(Part::new(1, 1));
        mesh.add_part(Part::new(2, 2));

        // Update indices
        mesh.update_part_indices();

        // Part 1 should have elements 0 and 2
        let part1 = mesh.get_part(0).unwrap();
        assert_eq!(part1.element_indices, vec![0, 2]);

        // Part 2 should have element 1
        let part2 = mesh.get_part(1).unwrap();
        assert_eq!(part2.element_indices, vec![1]);
    }

    #[test]
    fn test_element_counts_total() {
        let counts = ElementCounts {
            solids: 10,
            shells: 20,
            thick_shells: 5,
            beams: 15,
            discretes: 2,
            sph: 100,
        };
        assert_eq!(counts.total(), 152);
    }

    #[test]
    fn test_bounding_box_empty_mesh() {
        let mut mesh = Mesh::new();
        assert!(mesh.bounding_box().is_none());
    }

    #[test]
    fn test_bounding_box_caching() {
        let mut mesh = Mesh::new();

        mesh.add_node(Node::new(1, Position::new(0.0, 0.0, 0.0)));
        mesh.add_node(Node::new(2, Position::new(1.0, 1.0, 1.0)));

        // First call computes bbox
        let bbox1 = mesh.bounding_box().unwrap();

        // Second call should return cached value
        let bbox2 = mesh.bounding_box().unwrap();

        assert_eq!(bbox1.min.x, bbox2.min.x);
        assert_eq!(bbox1.max.x, bbox2.max.x);

        // Adding a node invalidates cache
        mesh.add_node(Node::new(3, Position::new(2.0, 2.0, 2.0)));
        let bbox3 = mesh.bounding_box().unwrap();

        assert_eq!(bbox3.max.x, 2.0);
    }
}
