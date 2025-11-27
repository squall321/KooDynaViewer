# KooDynaViewer Improvement Plan

## Overview

This document outlines the improvements needed for the KooDynaViewer project based on the LS-DYNA Database Binary Output documentation (`ls-dyna_database.txt`) and analysis of the current implementation.

---

## 1. WebGPU Troubleshooting Dialog

### Problem
WebGPU hardware acceleration settings cannot be modified from a web application for security reasons. Users need to manually configure Chrome flags if WebGPU fails.

### Solution
Add a help dialog that appears when:
- WebGPU is not supported
- GPU device is lost
- Software rendering is detected

### Implementation
**File:** `apps/web/src/components/WebGPUHelpDialog.tsx`

```tsx
// Dialog content should include:
// 1. Chrome flags to enable:
//    - chrome://flags/#ignore-gpu-blocklist
//    - chrome://flags/#enable-vulkan
//    - chrome://flags/#enable-unsafe-webgpu
// 2. How to restart Chrome
// 3. Link to chrome://gpu for diagnostics
```

---

## 2. D3plot Parser Improvements

### 2.1 Control Data - Missing Fields

**Current Status:** Basic fields parsed
**Missing Fields:** (from ls-dyna_database.txt lines 436-505)

| Field | Word | Description | Priority |
|-------|------|-------------|----------|
| NEL20 | 64 | 20-node solid hexahedron elements | Medium |
| NT3D | 65 | Thermal element variables | Low |
| NEL27 | 66 | 27-node solid hexahedron elements | Low |
| NEIPB | 67 | Beam history variables per integration point | Medium |
| NEL21P | 68 | 21-node solid pentahedron elements | Low |
| NEL15T | 69 | 15-node solid tetrahedron elements | Low |
| SOLENG | 70 | Position of internal energy density for solids | Medium |
| QUADR | 74 | Higher order element output flag | Low |
| CUBIC | 75 | Cubic element output flag | Low |
| NBRANCH | 77 | Number of post branches | Low |
| PENOUT | 78 | Contact penetration output flag | Medium |
| ENGOUT | 79 | Contact energy density output flag | Medium |

**File:** `crates/koodyna-parser/src/d3plot/control.rs`

### 2.2 Geometry Parsing - Missing Element Types

**Current Status:**
- Solid8 (8-node hex)
- Shell4/Shell3 (quad/tri)
- Beam2 (2-node beam)
- ThickShell8

**Missing:**
1. **10-node Tetrahedron** (NEL8 < 0)
   - Currently only skipping extra nodes, not parsing them

2. **8-node Shell** (NEL48 > 0, line 811-813)
   - 5 words per element: internal id + 4 extra nodes

3. **Higher-order solids** (EXTRA > 0):
   - 20-node hex (NEL20, 13 words per element)
   - 27-node hex (NEL27, 28 words per element)
   - 21-node pentahedron (NEL21P, 22 words per element)
   - 15-node tetrahedron (NEL15T, 8 words per element)

**File:** `crates/koodyna-parser/src/d3plot/geometry.rs`

### 2.3 State Data Parsing - Missing Data

**Current Status:**
- Time, Global vars, Nodal data, Basic element data

**Missing:**

#### a. NDIM Flag Handling (lines 227-238)
```
NDIM encoding:
- 5/7: MATTYP section present
- 8/9: Rigid body motion data at end of state
- 9: Rigid road surface data included
```

**Current Bug:** `dimensions()` returns constant 3, but should handle NDIM properly for state parsing.

#### b. Thermal Element Data (line 1842)
If NT3D > 0, NT3D * NEL8 thermal element values after node data.

#### c. Element Deletion Table (lines 2076-2082)
If MDLOPT >= 1:
- MDLOPT=1: NUMNP visibility flags
- MDLOPT=2: Element material numbers or 0 if deleted

#### d. Rigid Body Motion Data (NDIM=8,9)
At end of each state for NDIM=8/9, motion data per rigid body:
- 3 translations, 3 rotations, 3 velocities, etc.

#### e. SPH Data (NMSPH > 0, lines 2086-2099)
Full SPH node/element state data with material number, radius, pressure, stress, etc.

**File:** `crates/koodyna-parser/src/d3plot/state.rs`

### 2.4 NARBS Improvements

**Current Status:** Basic node/element ID mapping

**Issues:**
1. **NSORT < 0 handling** (line 681-687)
   - Need to read 16 control words instead of 10
   - Material numbers may not be in ascending order

2. **Missing fields:**
   - NUMRBS (Total number of nodal rigid body constraint sets)
   - NMMAT (Total number of materials)

**File:** `crates/koodyna-parser/src/d3plot/narbs.rs`

### 2.5 Shell Element Data Structure

**Current Issue:** Shell data parsing uses simple flat array but LS-DYNA has complex structure.

**Correct Structure** (lines 2001-2072):
```
Per shell element (NV2D values):
  For each integration point (MAXINT times):
    - 6 stress components (if IOSHL[0]=1)
    - 1 plastic strain (if IOSHL[1]=1)
    - NEIPS history variables
  Then:
    - 8 force resultants (if IOSHL[2]=1): Mx, My, Mxy, Qx, Qy, Nx, Ny, Nxy
    - 4 values (if IOSHL[3]=1): thickness, 2 element vars, internal energy
    - 12 strain values (if ISTRN=1): 6 inner + 6 outer surface strains
```

**Improvement:** Create proper struct for shell element data with accessor methods.

### 2.6 Solid Element Data Structure

**Correct Structure** (lines 1887-1918):
```
Per solid element (NV3D values):
  - 6 stress components: Sigma-x, y, z, xy, yz, zx
  - 1 plastic strain
  - NEIPH extra values:
    - History variables
    - If ISTRN=1, last 6 are strain: ex, ey, ez, exy, eyz, exz
```

---

## 3. Implementation Priority

### Phase 1: Critical Fixes
1. **WebGPU troubleshooting dialog** (User experience)
2. **NDIM flag proper handling** (Data correctness)
3. **Shell/Solid data structure parsing** (Result visualization)

### Phase 2: Extended Element Support
1. Higher-order solid elements (20, 27-node)
2. 10-node tetrahedron proper parsing
3. 8-node shell elements

### Phase 3: Advanced Features
1. Rigid body motion data
2. SPH particle support
3. Element deletion table
4. Contact output data (PENOUT, ENGOUT)

---

## 4. Files to Modify

| File | Changes |
|------|---------|
| `apps/web/src/components/WebGPUHelpDialog.tsx` | **New file** |
| `apps/web/src/App.tsx` | Add dialog trigger |
| `packages/viewer/src/components/Viewport.tsx` | Add error detection |
| `crates/koodyna-parser/src/d3plot/control.rs` | Add missing fields |
| `crates/koodyna-parser/src/d3plot/geometry.rs` | Higher-order elements |
| `crates/koodyna-parser/src/d3plot/state.rs` | Proper data structures |
| `crates/koodyna-parser/src/d3plot/mod.rs` | New word addresses |

---

## 5. Testing Strategy

1. **Unit tests** for each new control word parser
2. **Integration tests** with sample d3plot files containing:
   - Various element types
   - Multiple states
   - Shell stress/strain data
3. **Visual regression tests** for WebGPU rendering

---

## 6. Reference Documentation

- `ls-dyna_database.txt` - LS-DYNA Binary Output Files (January 2023)
- Control Data: Lines 199-505
- Geometry Data: Lines 626-866
- State Data: Lines 1802-2082

---

## 7. Implementation Progress

### Phase 1 - Completed (2025-11-26)

#### 1.1 WebGPU Troubleshooting Dialog

- **Status:** COMPLETED
- **Files Modified:**
  - `apps/web/src/components/WebGPUHelpDialog.tsx` - New component created
  - `apps/web/src/App.tsx` - Dialog integration with error handling
  - `packages/viewer/src/components/Viewport.tsx` - Added `onError` callback

#### 1.2 Control Data Fields Extended

- **Status:** COMPLETED
- **Files Modified:**
  - `crates/koodyna-parser/src/d3plot/mod.rs` - Added word addresses for:
    - Words 48-57: NCFDV1, NCFDV2, NADAPT, NMMAT, NUMFLUID, INN, NPEFG
    - Words 64-81: NEL20, NT3D, NEL27, NEIPB, NEL21P, NEL15T, SOLENG, NEL20T, NEL40P, NEL64, QUADR, CUBIC, TSHENG, NBRANCH, PENOUT, ENGOUT, BEMENG, KINENG
  - `crates/koodyna-parser/src/d3plot/control.rs`:
    - Added 28 new fields to `ControlData` struct
    - Extended `parse()` to read EXTRA control words when EXTRA > 0
    - Added convenience methods:
      - `has_thermal_data()`, `has_contact_penetration()`, `has_contact_energy()`, `has_kinetic_energy()`
      - `has_mattyp()`, `has_rigid_body_motion()`, `has_rigid_road_surface()`
      - `total_higher_order_elements()`, `has_higher_order_solids()`
      - `geometry_start_offset()`
    - Fixed `dimensions()` to always return 3 (node coordinates are always 3D)
    - Updated tests for new NDIM flag handling

#### 1.3 Shell/Solid Element Data Structures

- **Status:** COMPLETED
- **Files Modified:**
  - `crates/koodyna-parser/src/d3plot/state.rs`:
    - Added `SolidStress` struct with `von_mises()` and `hydrostatic()` methods
    - Added `SolidStrain` struct with `equivalent()` and `volumetric()` methods
    - Added `ShellStress` struct with `von_mises()` method
    - Added `ShellResultants` struct (Mx, My, Mxy, Qx, Qy, Nx, Ny, Nxy)
    - Added accessor methods to `StateData`:
      - `get_solid_stress()`, `get_solid_plastic_strain()`, `get_solid_strain()`
      - `get_shell_stress()`, `get_shell_resultants()`, `get_shell_thickness()`
  - `crates/koodyna-parser/src/d3plot/mod.rs`:
    - Exported new types: `SolidStress`, `SolidStrain`, `ShellStress`, `ShellResultants`

### Remaining Work

#### Phase 2: Extended Element Support

- [ ] Higher-order solid element geometry parsing (NEL20, NEL27, etc.)
- [ ] 10-node tetrahedron proper parsing
- [ ] 8-node shell elements

#### Phase 3: Advanced Features

- [ ] Rigid body motion data parsing
- [ ] SPH particle support
- [ ] Element deletion table
- [ ] Contact output data (PENOUT, ENGOUT)
