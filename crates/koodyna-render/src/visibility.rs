//! Part visibility and layer management.
//!
//! Provides visibility control for parts, elements, and layers.

use std::collections::{HashMap, HashSet};

/// Visibility state for an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VisibilityState {
    /// Fully visible
    #[default]
    Visible,
    /// Hidden
    Hidden,
    /// Semi-transparent (ghosted)
    Ghosted,
    /// Wireframe only
    Wireframe,
}

/// Part visibility information.
#[derive(Debug, Clone)]
pub struct PartVisibility {
    /// Part ID
    pub id: u32,
    /// Part name (optional)
    pub name: Option<String>,
    /// Visibility state
    pub state: VisibilityState,
    /// Custom color override (if any)
    pub color_override: Option<[f32; 4]>,
    /// Transparency (0.0 = opaque, 1.0 = fully transparent)
    pub transparency: f32,
    /// Is part locked (cannot be hidden by global operations)
    pub locked: bool,
}

impl PartVisibility {
    /// Create a new part visibility entry.
    pub fn new(id: u32) -> Self {
        Self {
            id,
            name: None,
            state: VisibilityState::Visible,
            color_override: None,
            transparency: 0.0,
            locked: false,
        }
    }

    /// Create with a name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Check if the part is visible (not hidden).
    pub fn is_visible(&self) -> bool {
        self.state != VisibilityState::Hidden
    }

    /// Check if the part is fully opaque.
    pub fn is_opaque(&self) -> bool {
        self.state == VisibilityState::Visible && self.transparency == 0.0
    }

    /// Set visibility state.
    pub fn set_state(&mut self, state: VisibilityState) {
        if !self.locked || state == VisibilityState::Visible {
            self.state = state;
        }
    }

    /// Show the part.
    pub fn show(&mut self) {
        self.state = VisibilityState::Visible;
    }

    /// Hide the part.
    pub fn hide(&mut self) {
        if !self.locked {
            self.state = VisibilityState::Hidden;
        }
    }

    /// Toggle visibility.
    pub fn toggle(&mut self) {
        if self.state == VisibilityState::Hidden {
            self.state = VisibilityState::Visible;
        } else if !self.locked {
            self.state = VisibilityState::Hidden;
        }
    }
}

/// Visibility manager for all parts.
#[derive(Debug, Clone, Default)]
pub struct VisibilityManager {
    /// Part visibility map
    parts: HashMap<u32, PartVisibility>,
    /// Visibility groups (layers)
    groups: HashMap<String, HashSet<u32>>,
    /// Global visibility filter
    global_filter: VisibilityFilter,
    /// History for undo/redo
    history: Vec<VisibilitySnapshot>,
    /// Current history index
    history_index: usize,
    /// Maximum history size
    max_history: usize,
}

impl VisibilityManager {
    /// Create a new visibility manager.
    pub fn new() -> Self {
        Self {
            parts: HashMap::new(),
            groups: HashMap::new(),
            global_filter: VisibilityFilter::default(),
            history: Vec::new(),
            history_index: 0,
            max_history: 50,
        }
    }

    /// Initialize with part IDs.
    pub fn initialize(&mut self, part_ids: impl IntoIterator<Item = u32>) {
        self.parts.clear();
        for id in part_ids {
            self.parts.insert(id, PartVisibility::new(id));
        }
        self.save_snapshot();
    }

    /// Get part visibility.
    pub fn get(&self, id: u32) -> Option<&PartVisibility> {
        self.parts.get(&id)
    }

    /// Get mutable part visibility.
    pub fn get_mut(&mut self, id: u32) -> Option<&mut PartVisibility> {
        self.parts.get_mut(&id)
    }

    /// Check if a part is visible (considering global filter).
    pub fn is_visible(&self, id: u32) -> bool {
        self.parts
            .get(&id)
            .map(|p| p.is_visible() && self.global_filter.passes(p))
            .unwrap_or(false)
    }

    /// Get all visible part IDs.
    pub fn visible_parts(&self) -> Vec<u32> {
        self.parts
            .iter()
            .filter(|(_, p)| p.is_visible() && self.global_filter.passes(p))
            .map(|(id, _)| *id)
            .collect()
    }

    /// Get all hidden part IDs.
    pub fn hidden_parts(&self) -> Vec<u32> {
        self.parts
            .iter()
            .filter(|(_, p)| !p.is_visible())
            .map(|(id, _)| *id)
            .collect()
    }

    /// Show a specific part.
    pub fn show(&mut self, id: u32) {
        if let Some(part) = self.parts.get_mut(&id) {
            part.show();
        }
    }

    /// Hide a specific part.
    pub fn hide(&mut self, id: u32) {
        if let Some(part) = self.parts.get_mut(&id) {
            part.hide();
        }
    }

    /// Toggle a specific part.
    pub fn toggle(&mut self, id: u32) {
        if let Some(part) = self.parts.get_mut(&id) {
            part.toggle();
        }
    }

    /// Show all parts.
    pub fn show_all(&mut self) {
        for part in self.parts.values_mut() {
            part.show();
        }
        self.save_snapshot();
    }

    /// Hide all parts.
    pub fn hide_all(&mut self) {
        for part in self.parts.values_mut() {
            part.hide();
        }
        self.save_snapshot();
    }

    /// Show only specified parts (hide others).
    pub fn show_only(&mut self, ids: &[u32]) {
        let id_set: HashSet<u32> = ids.iter().copied().collect();
        for (id, part) in self.parts.iter_mut() {
            if id_set.contains(id) {
                part.show();
            } else {
                part.hide();
            }
        }
        self.save_snapshot();
    }

    /// Invert visibility of all parts.
    pub fn invert(&mut self) {
        for part in self.parts.values_mut() {
            part.toggle();
        }
        self.save_snapshot();
    }

    /// Set ghosted mode for specified parts.
    pub fn ghost(&mut self, ids: &[u32]) {
        for id in ids {
            if let Some(part) = self.parts.get_mut(id) {
                part.set_state(VisibilityState::Ghosted);
            }
        }
    }

    /// Set wireframe mode for specified parts.
    pub fn wireframe(&mut self, ids: &[u32]) {
        for id in ids {
            if let Some(part) = self.parts.get_mut(id) {
                part.set_state(VisibilityState::Wireframe);
            }
        }
    }

    // Group management

    /// Create a visibility group.
    pub fn create_group(&mut self, name: impl Into<String>) {
        let name = name.into();
        if !self.groups.contains_key(&name) {
            self.groups.insert(name, HashSet::new());
        }
    }

    /// Add parts to a group.
    pub fn add_to_group(&mut self, group: &str, ids: &[u32]) {
        if let Some(group_parts) = self.groups.get_mut(group) {
            for id in ids {
                group_parts.insert(*id);
            }
        }
    }

    /// Remove parts from a group.
    pub fn remove_from_group(&mut self, group: &str, ids: &[u32]) {
        if let Some(group_parts) = self.groups.get_mut(group) {
            for id in ids {
                group_parts.remove(id);
            }
        }
    }

    /// Show all parts in a group.
    pub fn show_group(&mut self, group: &str) {
        if let Some(ids) = self.groups.get(group).cloned() {
            for id in ids {
                self.show(id);
            }
            self.save_snapshot();
        }
    }

    /// Hide all parts in a group.
    pub fn hide_group(&mut self, group: &str) {
        if let Some(ids) = self.groups.get(group).cloned() {
            for id in ids {
                self.hide(id);
            }
            self.save_snapshot();
        }
    }

    /// Delete a group.
    pub fn delete_group(&mut self, group: &str) {
        self.groups.remove(group);
    }

    /// Get group names.
    pub fn group_names(&self) -> Vec<&str> {
        self.groups.keys().map(|s| s.as_str()).collect()
    }

    // History management

    /// Save current state to history.
    pub fn save_snapshot(&mut self) {
        // Remove any future history if we're not at the end
        if self.history_index < self.history.len() {
            self.history.truncate(self.history_index);
        }

        // Create snapshot
        let snapshot = VisibilitySnapshot {
            states: self
                .parts
                .iter()
                .map(|(id, p)| (*id, p.state))
                .collect(),
        };

        self.history.push(snapshot);

        // Trim history if too long
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }

        self.history_index = self.history.len();
    }

    /// Undo last visibility change.
    pub fn undo(&mut self) -> bool {
        if self.history_index > 1 {
            self.history_index -= 1;
            self.apply_snapshot(self.history_index - 1);
            true
        } else {
            false
        }
    }

    /// Redo last undone visibility change.
    pub fn redo(&mut self) -> bool {
        if self.history_index < self.history.len() {
            self.apply_snapshot(self.history_index);
            self.history_index += 1;
            true
        } else {
            false
        }
    }

    /// Apply a snapshot from history.
    fn apply_snapshot(&mut self, index: usize) {
        if let Some(snapshot) = self.history.get(index) {
            for (id, state) in &snapshot.states {
                if let Some(part) = self.parts.get_mut(id) {
                    part.state = *state;
                }
            }
        }
    }

    /// Get global filter.
    pub fn filter(&self) -> &VisibilityFilter {
        &self.global_filter
    }

    /// Get mutable global filter.
    pub fn filter_mut(&mut self) -> &mut VisibilityFilter {
        &mut self.global_filter
    }

    /// Get statistics.
    pub fn stats(&self) -> VisibilityStats {
        let mut stats = VisibilityStats::default();
        stats.total = self.parts.len();

        for part in self.parts.values() {
            match part.state {
                VisibilityState::Visible => stats.visible += 1,
                VisibilityState::Hidden => stats.hidden += 1,
                VisibilityState::Ghosted => stats.ghosted += 1,
                VisibilityState::Wireframe => stats.wireframe += 1,
            }
        }

        stats
    }
}

/// Visibility filter for global filtering.
#[derive(Debug, Clone, Default)]
pub struct VisibilityFilter {
    /// Show only parts matching these IDs (empty = show all)
    pub include_ids: HashSet<u32>,
    /// Hide parts matching these IDs
    pub exclude_ids: HashSet<u32>,
    /// Minimum transparency to show
    pub min_transparency: f32,
    /// Maximum transparency to show
    pub max_transparency: f32,
    /// Filter enabled
    pub enabled: bool,
}

impl VisibilityFilter {
    /// Create a new filter.
    pub fn new() -> Self {
        Self {
            include_ids: HashSet::new(),
            exclude_ids: HashSet::new(),
            min_transparency: 0.0,
            max_transparency: 1.0,
            enabled: false,
        }
    }

    /// Check if a part passes the filter.
    pub fn passes(&self, part: &PartVisibility) -> bool {
        if !self.enabled {
            return true;
        }

        // Check exclude list first
        if self.exclude_ids.contains(&part.id) {
            return false;
        }

        // Check include list (if not empty)
        if !self.include_ids.is_empty() && !self.include_ids.contains(&part.id) {
            return false;
        }

        // Check transparency range
        if part.transparency < self.min_transparency || part.transparency > self.max_transparency {
            return false;
        }

        true
    }

    /// Reset the filter.
    pub fn reset(&mut self) {
        self.include_ids.clear();
        self.exclude_ids.clear();
        self.min_transparency = 0.0;
        self.max_transparency = 1.0;
        self.enabled = false;
    }
}

/// Snapshot of visibility states for history.
#[derive(Debug, Clone)]
struct VisibilitySnapshot {
    states: HashMap<u32, VisibilityState>,
}

/// Visibility statistics.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisibilityStats {
    /// Total number of parts
    pub total: usize,
    /// Number of visible parts
    pub visible: usize,
    /// Number of hidden parts
    pub hidden: usize,
    /// Number of ghosted parts
    pub ghosted: usize,
    /// Number of wireframe parts
    pub wireframe: usize,
}

impl VisibilityStats {
    /// Format as string.
    pub fn format(&self) -> String {
        format!(
            "Visible: {}/{} | Hidden: {} | Ghosted: {} | Wireframe: {}",
            self.visible, self.total, self.hidden, self.ghosted, self.wireframe
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_visibility() {
        let mut part = PartVisibility::new(1);

        assert!(part.is_visible());
        assert!(part.is_opaque());

        part.hide();
        assert!(!part.is_visible());

        part.show();
        assert!(part.is_visible());

        part.toggle();
        assert!(!part.is_visible());
    }

    #[test]
    fn test_locked_part() {
        let mut part = PartVisibility::new(1);
        part.locked = true;

        part.hide();
        assert!(part.is_visible()); // Should still be visible

        part.toggle();
        assert!(part.is_visible()); // Should still be visible
    }

    #[test]
    fn test_visibility_manager() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3, 4, 5]);

        assert_eq!(manager.visible_parts().len(), 5);

        manager.hide(1);
        manager.hide(2);

        assert_eq!(manager.visible_parts().len(), 3);
        assert_eq!(manager.hidden_parts().len(), 2);

        manager.show_all();
        assert_eq!(manager.visible_parts().len(), 5);
    }

    #[test]
    fn test_show_only() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3, 4, 5]);

        manager.show_only(&[1, 3]);

        assert!(manager.is_visible(1));
        assert!(!manager.is_visible(2));
        assert!(manager.is_visible(3));
        assert!(!manager.is_visible(4));
        assert!(!manager.is_visible(5));
    }

    #[test]
    fn test_invert() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3]);

        manager.hide(1);
        manager.invert();

        assert!(manager.is_visible(1));
        assert!(!manager.is_visible(2));
        assert!(!manager.is_visible(3));
    }

    #[test]
    fn test_groups() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3, 4, 5]);

        manager.create_group("group1");
        manager.add_to_group("group1", &[1, 2, 3]);

        manager.hide_group("group1");

        assert!(!manager.is_visible(1));
        assert!(!manager.is_visible(2));
        assert!(!manager.is_visible(3));
        assert!(manager.is_visible(4));
        assert!(manager.is_visible(5));
    }

    #[test]
    fn test_undo_redo() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3]);

        // Initial state: all visible
        manager.hide(1);
        manager.save_snapshot();

        // Now 1 is hidden
        assert!(!manager.is_visible(1));

        manager.undo();
        // Back to all visible
        assert!(manager.is_visible(1));

        manager.redo();
        // 1 is hidden again
        assert!(!manager.is_visible(1));
    }

    #[test]
    fn test_stats() {
        let mut manager = VisibilityManager::new();
        manager.initialize(vec![1, 2, 3, 4, 5]);

        manager.hide(1);
        manager.ghost(&[2]);
        manager.wireframe(&[3]);

        let stats = manager.stats();
        assert_eq!(stats.total, 5);
        assert_eq!(stats.visible, 2);
        assert_eq!(stats.hidden, 1);
        assert_eq!(stats.ghosted, 1);
        assert_eq!(stats.wireframe, 1);
    }
}
