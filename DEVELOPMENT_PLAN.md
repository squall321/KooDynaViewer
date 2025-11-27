# KooDynaViewer - LS-DYNA Visualization Platform Development Plan

## 프로젝트 개요

**목표**: LS-DYNA 결과 파일을 시각화하는 고성능 크로스플랫폼 뷰어 개발
- PyVista 대비 10배 이상 빠른 렌더링 성능
- 로컬 앱 (Native Desktop) + 웹 앱 동시 지원
- Vulkan/WebGPU 기반 최신 그래픽스 파이프라인
- Rust 코어 엔진으로 메모리 안전성 및 성능 확보

---

## 기존 C++ 레퍼런스 코드 활용

### 레퍼런스 코드 구조 (`references_cpp/`)

기존에 개발된 C++ d3plot 파서를 Rust로 포팅하여 개발 시간을 단축합니다.

```
references_cpp/
├── D3plotReader.cpp           # 메인 리더 클래스 → Rust D3plotReader
├── core/
│   ├── BinaryReader.cpp       # 이진 파일 읽기 → Rust BinaryReader
│   └── FileFamily.cpp         # 파일 패밀리 관리 (d3plot01, 02...)
├── data/
│   ├── ControlData.cpp        # 제어 데이터 구조체
│   ├── Mesh.cpp               # 메시 데이터 구조체
│   └── StateData.cpp          # 상태 데이터 (시간별 결과)
├── parsers/
│   ├── ControlDataParser.cpp  # 제어 데이터 파싱 (64+ words)
│   ├── GeometryParser.cpp     # 노드/요소 파싱
│   ├── StateDataParser.cpp    # 상태 데이터 파싱
│   ├── NARBSParser.cpp        # NARBS 섹션 파싱
│   └── TitlesParser.cpp       # 타이틀 파싱
├── query/
│   ├── D3plotQuery.cpp        # 쿼리 엔진
│   ├── PartSelector.cpp       # 파트 선택
│   ├── TimeSelector.cpp       # 시간 선택
│   ├── QuantitySelector.cpp   # 물리량 선택
│   └── writers/
│       ├── CSVWriter.cpp      # CSV 출력
│       ├── JSONWriter.cpp     # JSON 출력
│       └── HDF5Writer.cpp     # HDF5 출력
└── render/
    └── LSPrePostRenderer.cpp  # 기존 렌더러 (참고용)
```

### C++ → Rust 포팅 전략

| C++ 모듈 | Rust 대응 | 포팅 우선순위 |
|----------|-----------|---------------|
| `BinaryReader` | `koodyna-parser/src/binary.rs` | **P0** (필수) |
| `ControlDataParser` | `koodyna-parser/src/d3plot/control.rs` | **P0** |
| `GeometryParser` | `koodyna-parser/src/d3plot/geometry.rs` | **P0** |
| `StateDataParser` | `koodyna-parser/src/d3plot/state.rs` | **P0** |
| `D3plotReader` | `koodyna-parser/src/d3plot/reader.rs` | **P0** |
| `FileFamily` | `koodyna-parser/src/d3plot/family.rs` | **P1** |
| `NARBSParser` | `koodyna-parser/src/d3plot/narbs.rs` | **P1** |
| `Query` 모듈 | `koodyna-core/src/query/` | **P2** |

### 주요 포팅 포인트

```cpp
// C++ 원본 (BinaryReader.cpp)
int32_t BinaryReader::read_int(size_t word_address) {
    size_t byte_offset = word_address * word_size_;
    file_.seekg(byte_offset, std::ios::beg);
    int32_t value;
    file_.read(reinterpret_cast<char*>(&value), sizeof(int32_t));
    // ... endian swap
    return value;
}
```

```rust
// Rust 포팅 (binary.rs)
impl BinaryReader {
    pub fn read_i32(&mut self, word_address: usize) -> io::Result<i32> {
        let byte_offset = word_address * self.word_size;
        self.file.seek(SeekFrom::Start(byte_offset as u64))?;
        let value = match self.endian {
            Endian::Little => self.file.read_i32::<LittleEndian>()?,
            Endian::Big => self.file.read_i32::<BigEndian>()?,
        };
        Ok(value)
    }
}
```

### 검증된 로직 재활용

- **포맷 감지**: 버전 번호(word 14)로 single/double, little/big endian 자동 감지
- **제어 데이터**: 64개 기본 제어 워드 + EXTRA 확장 워드 파싱
- **IOSHL/IOSOL 플래그**: Shell 출력 옵션 계산 로직
- **파일 패밀리**: d3plot, d3plot01, d3plot02... 자동 탐색

---

## 기술 스택 결정

### 핵심 기술 선택 근거

| 기술 | 선택 이유 |
|------|-----------|
| **Rust** | 메모리 안전성, C++ 수준 성능, WASM 컴파일 지원, 현대적 패키지 관리 |
| **wgpu** | Vulkan/Metal/DX12/WebGPU 통합 추상화, Rust 네이티브 |
| **Vulkan** | OpenGL 대비 20-30% 성능 향상, 멀티스레드 커맨드 버퍼, 명시적 메모리 관리 |
| **WebGPU** | 브라우저 네이티브 GPU 가속, Vulkan과 유사한 API 설계 |
| **Tauri** | 로컬 앱 프레임워크, Electron 대비 10배 작은 바이너리, Rust 백엔드 |
| **TypeScript** | 웹 프론트엔드 언어, 타입 안전성, 성숙한 생태계 (React/Vue 등) |

### 아키텍처 다이어그램 (컴포넌트 중심)

핵심 철학: **`@koodyna/viewer` 컴포넌트가 완결성을 가지며, 앱은 이를 활용하는 래퍼**

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                    KooDynaViewer Architecture                            │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                   Application Layer (Thin Wrapper)                │   │
│  │  ┌─────────────────────┐    ┌─────────────────────────────────┐  │   │
│  │  │   Desktop App       │    │        Web App                  │  │   │
│  │  │   (Tauri Shell)     │    │   (React Shell / Demo Site)     │  │   │
│  │  └──────────┬──────────┘    └───────────────┬─────────────────┘  │   │
│  └─────────────┼───────────────────────────────┼────────────────────┘   │
│                │                               │                         │
│                ▼                               ▼                         │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │            📦 @koodyna/viewer (NPM Package)                       │   │
│  │  ┌────────────────────────────────────────────────────────────┐  │   │
│  │  │  <D3plotViewer />  - 메인 뷰어 컴포넌트                      │  │   │
│  │  │    Props:                                                   │  │   │
│  │  │    - source: File | URL | ArrayBuffer                      │  │   │
│  │  │    - onLoad, onError, onFrameChange                        │  │   │
│  │  │    - contourVariable, colorMap, sectionPlanes              │  │   │
│  │  └────────────────────────────────────────────────────────────┘  │   │
│  │  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌────────────┐  │   │
│  │  │ContourPanel │ │PartTree    │ │Timeline     │ │SectionPanel│  │   │
│  │  └─────────────┘ └─────────────┘ └─────────────┘ └────────────┘  │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                     Core Engine (Rust → WASM)                     │   │
│  │  ┌──────────────┐ ┌──────────────┐ ┌──────────────────────────┐  │   │
│  │  │  d3plot      │ │ Mesh Engine  │ │   Render Engine          │  │   │
│  │  │  Parser      │ │ (Topology)   │ │   (wgpu → WebGPU)        │  │   │
│  │  └──────────────┘ └──────────────┘ └──────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                    │                                     │
│                                    ▼                                     │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    Graphics Backend (wgpu)                        │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐               │   │
│  │  │   Vulkan    │  │    Metal    │  │   WebGPU    │               │   │
│  │  │  (Desktop)  │  │  (Desktop)  │  │  (Browser)  │               │   │
│  │  └─────────────┘  └─────────────┘  └─────────────┘               │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

### 컴포넌트 사용 예시

```tsx
// 외부 프로젝트에서 간단히 import하여 사용
import { D3plotViewer } from '@koodyna/viewer';

function MyApp() {
  return (
    <D3plotViewer
      source="https://example.com/results/crash.d3plot"
      contourVariable="von_mises_stress"
      colorMap="jet"
      onLoad={(info) => console.log(`Loaded: ${info.nodeCount} nodes`)}
    />
  );
}
```

```tsx
// 파일 드래그 앤 드롭
import { D3plotViewer, useD3plotLoader } from '@koodyna/viewer';

function MyApp() {
  const { file, setFile, loading } = useD3plotLoader();

  return (
    <div onDrop={(e) => setFile(e.dataTransfer.files[0])}>
      {file ? (
        <D3plotViewer source={file} />
      ) : (
        <p>Drop d3plot file here</p>
      )}
    </div>
  );
}
```

---

## Phase 1: 기반 인프라 구축 (Foundation)

### 1.1 개발 환경 설정

#### Apptainer 컨테이너 정의
```bash
# 컨테이너 구성 요소
- Base: Ubuntu 22.04 LTS
- Rust: 1.75+ (stable)
- Vulkan SDK: 1.3.x
- LLVM: 17+ (WASM 빌드용)
- wasm-pack, trunk (웹 빌드 도구)
- Node.js 20 LTS (Tauri 빌드용)
- Cross-compilation toolchains (Windows, macOS)
```

### 1.2 크로스 플랫폼 빌드 전략

#### 지원 플랫폼

| 플랫폼 | 아키텍처 | Graphics Backend | 빌드 방식 |
|--------|----------|------------------|-----------|
| **Linux** | x86_64, aarch64 | Vulkan | Native |
| **Windows** | x86_64 | Vulkan/DX12 | Cross-compile (Linux) |
| **macOS** | x86_64, aarch64 | Metal | CI (GitHub Actions) |
| **Web** | WASM | WebGPU/WebGL2 | Native |

#### Rust 크로스 컴파일 설정

```bash
# 1. Windows 크로스 컴파일 툴체인 설치 (Linux에서)
rustup target add x86_64-pc-windows-gnu
sudo apt install mingw-w64

# 2. Cargo 크로스 컴파일 설정
# ~/.cargo/config.toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
ar = "x86_64-w64-mingw32-ar"

# 3. 또는 cross 사용 (Docker 기반, 더 안정적)
cargo install cross
cross build --target x86_64-pc-windows-gnu --release
```

#### wgpu 크로스 플랫폼 지원

```rust
// crates/koodyna-render/src/backend.rs
use wgpu::Backends;

pub fn get_backends() -> Backends {
    #[cfg(target_os = "windows")]
    { Backends::VULKAN | Backends::DX12 }

    #[cfg(target_os = "macos")]
    { Backends::METAL }

    #[cfg(target_os = "linux")]
    { Backends::VULKAN }

    #[cfg(target_arch = "wasm32")]
    { Backends::BROWSER_WEBGPU | Backends::GL }
}
```

#### Tauri 크로스 컴파일

```bash
# Linux에서 Windows 빌드
# 1. tauri.conf.json 설정
{
  "build": {
    "beforeBuildCommand": "pnpm build",
    "beforeDevCommand": "pnpm dev"
  },
  "bundle": {
    "targets": ["msi", "nsis"]  // Windows 인스톨러
  }
}

# 2. 크로스 빌드 실행
cargo tauri build --target x86_64-pc-windows-gnu
```

#### GitHub Actions CI/CD 설정

```yaml
# .github/workflows/release.yml
name: Release

on:
  push:
    tags: ['v*']

jobs:
  build-linux:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install dependencies
        run: |
          sudo apt update
          sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev
      - name: Build
        run: cargo tauri build
      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: linux-build
          path: target/release/bundle/

  build-windows:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install cross-compilation tools
        run: |
          sudo apt install -y mingw-w64
          rustup target add x86_64-pc-windows-gnu
      - name: Build for Windows
        run: |
          cargo install cross
          cross build --target x86_64-pc-windows-gnu --release
      # 또는 Windows runner 사용
    # runs-on: windows-latest 로 변경하면 네이티브 빌드

  build-macos:
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v4
      - name: Build
        run: cargo tauri build
      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: macos-build
          path: target/release/bundle/

  build-wasm:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install wasm-pack
        run: cargo install wasm-pack
      - name: Build WASM
        run: wasm-pack build --target web crates/koodyna-wasm
      - name: Build Web App
        run: pnpm --filter @koodyna/web build
```

#### 플랫폼별 주의사항

| 플랫폼 | 주의사항 |
|--------|----------|
| **Windows** | MinGW vs MSVC: MinGW가 크로스 컴파일 용이, MSVC는 네이티브만 |
| **Windows** | Vulkan 런타임 필요 (대부분 GPU 드라이버에 포함) |
| **macOS** | Apple Silicon (M1/M2)은 `aarch64-apple-darwin` 타겟 |
| **macOS** | 코드 서명 필요 (배포 시) |
| **Linux** | `libwebkit2gtk-4.1-dev` 필수 (Tauri) |
| **WASM** | `wasm32-unknown-unknown` 타겟, WebGPU 폴백 필요 |

#### Apptainer 크로스 컴파일 환경

```singularity
# container/koodyna-cross.def
Bootstrap: docker
From: ubuntu:22.04

%post
    apt-get update && apt-get install -y \
        # 기본 빌드 도구
        build-essential cmake git curl pkg-config \
        # Windows 크로스 컴파일
        mingw-w64 \
        # Tauri 의존성
        libwebkit2gtk-4.1-dev libappindicator3-dev \
        librsvg2-dev patchelf

    # Rust + 크로스 타겟
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    . "$HOME/.cargo/env"
    rustup target add x86_64-pc-windows-gnu
    rustup target add wasm32-unknown-unknown
    rustup target add aarch64-unknown-linux-gnu

    # cross (Docker-in-Docker 필요 없는 경우)
    cargo install cross

    # wasm-pack
    cargo install wasm-pack

%environment
    export PATH="/root/.cargo/bin:$PATH"
```

#### 작업 항목
- [ ] **1.1.1** Apptainer Definition 파일 작성 (`koodyna.def`)
- [ ] **1.1.2** Vulkan 드라이버 및 SDK 설치 스크립트
- [ ] **1.1.3** Rust 툴체인 설정 (stable + wasm32-unknown-unknown)
- [ ] **1.1.4** CI/CD 파이프라인 구축 (GitHub Actions)
- [ ] **1.1.5** 개발/테스트/프로덕션 환경 분리

### 1.2 프로젝트 구조 초기화

```text
KooDynaViewer/
├── Cargo.toml                 # Rust Workspace 루트
├── references_cpp/            # 기존 C++ 레퍼런스 코드 (포팅 참조용)
│
├── crates/                    # Rust 코어 라이브러리
│   ├── koodyna-core/          # 핵심 데이터 구조 및 알고리즘
│   │   ├── src/
│   │   │   ├── mesh/          # 메시 데이터 구조
│   │   │   ├── topology/      # 위상 처리
│   │   │   └── math/          # 수학 유틸리티
│   │   └── Cargo.toml
│   │
│   ├── koodyna-parser/        # LS-DYNA 파일 파서 (C++ 포팅)
│   │   ├── src/
│   │   │   ├── binary.rs      # BinaryReader (C++ 포팅)
│   │   │   ├── d3plot/        # d3plot 파서
│   │   │   │   ├── reader.rs  # D3plotReader
│   │   │   │   ├── control.rs # ControlDataParser
│   │   │   │   ├── geometry.rs# GeometryParser
│   │   │   │   ├── state.rs   # StateDataParser
│   │   │   │   └── family.rs  # FileFamily
│   │   │   └── binout/        # binout 파서 (향후)
│   │   └── Cargo.toml
│   │   # NOTE: keyword 파서는 향후 별도 Phase에서 개발
│   │
│   ├── koodyna-render/        # 렌더링 엔진 (wgpu)
│   │   ├── src/
│   │   │   ├── pipeline/      # 렌더 파이프라인
│   │   │   ├── shaders/       # WGSL 셰이더
│   │   │   ├── contour/       # 컨투어 렌더링
│   │   │   └── section/       # 단면 절단
│   │   └── Cargo.toml
│   │
│   └── koodyna-wasm/          # WASM 바인딩 (웹용)
│       └── Cargo.toml
│
├── packages/                  # 📦 NPM 패키지 (핵심!)
│   │
│   └── viewer/                # @koodyna/viewer - 메인 뷰어 컴포넌트
│       ├── src/
│       │   ├── index.ts       # 패키지 엔트리포인트
│       │   ├── D3plotViewer.tsx      # 메인 뷰어 컴포넌트
│       │   ├── components/
│       │   │   ├── Viewport/         # WebGPU 렌더링 캔버스
│       │   │   ├── ContourPanel/     # 컨투어 설정
│       │   │   ├── PartTree/         # 파트 트리
│       │   │   ├── Timeline/         # 애니메이션 타임라인
│       │   │   ├── SectionPanel/     # 단면 절단
│       │   │   └── ColorLegend/      # 컬러 범례
│       │   ├── hooks/
│       │   │   ├── useD3plot.ts      # d3plot 로딩 훅
│       │   │   ├── useViewer.ts      # 뷰어 상태 훅
│       │   │   ├── useContour.ts     # 컨투어 훅
│       │   │   └── useWebGPU.ts      # WebGPU 초기화 훅
│       │   ├── loaders/
│       │   │   ├── FileLoader.ts     # File 객체 로딩
│       │   │   ├── UrlLoader.ts      # URL 로딩 (fetch)
│       │   │   └── BufferLoader.ts   # ArrayBuffer 로딩
│       │   ├── store/
│       │   │   └── viewerStore.ts    # Zustand 상태 관리
│       │   ├── types/
│       │   │   └── index.ts          # TypeScript 타입 정의
│       │   └── wasm/
│       │       └── bindings.ts       # WASM 바인딩
│       ├── package.json       # @koodyna/viewer
│       ├── tsconfig.json
│       ├── vite.config.ts     # 라이브러리 빌드 설정
│       └── README.md          # 사용법 문서
│
├── apps/
│   ├── desktop/               # Tauri 데스크톱 앱 (Thin Wrapper)
│   │   ├── src-tauri/         # Rust 백엔드
│   │   │   ├── src/
│   │   │   ├── Cargo.toml
│   │   │   └── tauri.conf.json
│   │   ├── src/               # @koodyna/viewer 를 사용하는 앱
│   │   │   ├── App.tsx
│   │   │   └── main.tsx
│   │   ├── package.json
│   │   └── vite.config.ts
│   │
│   └── web/                   # 웹 데모 사이트 (Thin Wrapper)
│       ├── src/
│       │   ├── App.tsx        # @koodyna/viewer 를 사용하는 데모
│       │   └── main.tsx
│       ├── package.json
│       ├── vite.config.ts
│       └── index.html
│
├── container/
│   ├── koodyna.def            # Apptainer 정의
│   └── scripts/               # 빌드 스크립트
│
├── tests/
│   ├── data/                  # 테스트 데이터 (샘플 d3plot)
│   └── benchmarks/            # 성능 벤치마크
│
├── docs/
│   ├── architecture/
│   └── api/
│
├── package.json               # 루트 (pnpm workspace)
├── pnpm-workspace.yaml        # pnpm 워크스페이스 설정
└── turbo.json                 # Turborepo 빌드 설정
```

#### 작업 항목
- [ ] **1.2.1** Cargo workspace 설정
- [ ] **1.2.2** 각 crate 초기 구조 생성
- [ ] **1.2.3** pnpm workspace 설정 (packages/, apps/)
- [ ] **1.2.4** @koodyna/viewer 패키지 초기화
- [ ] **1.2.5** 공통 에러 타입 정의
- [ ] **1.2.6** 로깅 인프라 구축 (tracing)
- [ ] **1.2.7** 테스트 프레임워크 설정

---

## Phase 2: 핵심 데이터 파서 개발 (Parser)

### 2.1 LS-DYNA 파일 포맷 분석

#### d3plot 파일 구조
```
┌────────────────────────────────────────┐
│           Control Data                 │  ← 파일 메타데이터
├────────────────────────────────────────┤
│         Geometry Data                  │  ← 노드/요소 정의
│  - Node coordinates                    │
│  - Element connectivity                │
│  - Part information                    │
├────────────────────────────────────────┤
│          State Data                    │  ← 시간별 결과
│  - Displacement                        │
│  - Stress/Strain                       │
│  - Velocity/Acceleration               │
└────────────────────────────────────────┘
```

### 2.2 고성능 파서 구현

#### 작업 항목
- [ ] **2.2.1** d3plot 헤더 파싱 (Control Words)
- [ ] **2.2.2** 노드 좌표 읽기 (이진 포맷)
- [ ] **2.2.3** 요소 연결성 파싱 (Solid, Shell, Beam)
- [ ] **2.2.4** Part/Material 정보 파싱
- [ ] **2.2.5** State 데이터 파싱 (시간 스텝별)
- [ ] **2.2.6** binout 파서 구현 (선택적)

> **Note**: keyword 파서는 현재 스코프에서 제외. 향후 별도 Phase에서 개발 예정.

#### 성능 최적화 전략
```rust
// 메모리 맵핑을 통한 고속 파일 읽기
use memmap2::MmapOptions;

// 병렬 청크 처리
use rayon::prelude::*;

// Zero-copy 파싱
use zerocopy::{AsBytes, FromBytes};
```

### 2.3 메시 데이터 구조

```rust
// 핵심 데이터 구조 설계
pub struct Mesh {
    pub nodes: NodeBuffer,        // GPU-friendly 노드 버퍼
    pub elements: ElementBuffer,  // 요소 연결성
    pub parts: Vec<Part>,         // 파트 정보
    pub states: StateManager,     // 시간 스텝 관리
}

pub struct NodeBuffer {
    pub positions: Vec<[f32; 3]>,  // SOA 레이아웃
    pub normals: Vec<[f32; 3]>,
    pub ids: Vec<u32>,
}

pub struct StateData {
    pub displacement: Vec<[f32; 3]>,
    pub stress: Vec<StressTensor>,
    pub strain: Vec<StrainTensor>,
    pub plastic_strain: Vec<f32>,
}
```

#### 작업 항목
- [ ] **2.3.1** NodeBuffer 구현 (GPU 전송 최적화)
- [ ] **2.3.2** ElementBuffer 구현 (인덱스 버퍼)
- [ ] **2.3.3** StateManager 구현 (프레임 캐싱)
- [ ] **2.3.4** 메시 토폴로지 계산 (인접 정보)
- [ ] **2.3.5** Octree/BVH 공간 인덱싱

---

## Phase 3: 렌더링 엔진 개발 (Rendering)

### 3.1 wgpu 기반 렌더 파이프라인

#### 렌더 파이프라인 아키텍처
```
┌─────────────────────────────────────────────────────────────┐
│                    Render Pipeline                           │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │
│  │ Vertex Stage │───▶│Fragment Stage│───▶│ Output Stage │   │
│  │              │    │              │    │              │   │
│  │ - Transform  │    │ - Lighting   │    │ - MSAA       │   │
│  │ - Normal     │    │ - Contour    │    │ - Tone Map   │   │
│  │ - Deform     │    │ - Texture    │    │ - Present    │   │
│  └──────────────┘    └──────────────┘    └──────────────┘   │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐   │
│  │              Compute Pipelines                        │   │
│  │  - Contour value interpolation                       │   │
│  │  - Section plane cutting                             │   │
│  │  - Mesh deformation                                  │   │
│  │  - Visibility culling (GPU-driven)                   │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

#### 작업 항목
- [ ] **3.1.1** wgpu 디바이스/큐 초기화
- [ ] **3.1.2** 버텍스 버퍼 레이아웃 정의
- [ ] **3.1.3** 기본 렌더 파이프라인 생성
- [ ] **3.1.4** 유니폼 버퍼 관리 (카메라, 조명)
- [ ] **3.1.5** 뎁스 버퍼 및 MSAA 설정

### 3.2 셰이더 개발 (WGSL)

```wgsl
// contour.wgsl - 컨투어 렌더링 셰이더 예시
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) scalar_value: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) contour_color: vec3<f32>,
}

@group(0) @binding(0) var<uniform> camera: CameraUniform;
@group(0) @binding(1) var<uniform> contour_params: ContourParams;
@group(0) @binding(2) var colormap_texture: texture_1d<f32>;
@group(0) @binding(3) var colormap_sampler: sampler;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_normal = in.normal;

    // Normalize scalar to [0, 1] for colormap lookup
    let normalized = (in.scalar_value - contour_params.min_val)
                   / (contour_params.max_val - contour_params.min_val);
    out.contour_color = textureSample(colormap_texture, colormap_sampler, normalized).rgb;

    return out;
}
```

#### 작업 항목
- [ ] **3.2.1** 기본 메시 렌더링 셰이더
- [ ] **3.2.2** Phong/PBR 라이팅 셰이더
- [ ] **3.2.3** 컨투어 컬러맵 셰이더
- [ ] **3.2.4** 와이어프레임 오버레이 셰이더
- [ ] **3.2.5** 엣지 검출 셰이더 (feature lines)
- [ ] **3.2.6** 단면 절단 셰이더

### 3.3 컨투어 시각화

#### 컬러맵 시스템
```rust
pub enum ColorMap {
    Jet,
    Viridis,
    Plasma,
    Rainbow,
    CoolWarm,
    Custom(Vec<[f32; 4]>),
}

pub struct ContourSettings {
    pub variable: ContourVariable,
    pub colormap: ColorMap,
    pub min_value: f32,
    pub max_value: f32,
    pub num_levels: u32,
    pub show_legend: bool,
}

pub enum ContourVariable {
    Displacement(Component),      // X, Y, Z, Magnitude
    Stress(StressComponent),      // XX, YY, ZZ, XY, YZ, ZX, VonMises, Principal
    Strain(StrainComponent),
    PlasticStrain,
    Velocity(Component),
    Custom(String),
}
```

#### 작업 항목
- [ ] **3.3.1** 컬러맵 텍스처 생성
- [ ] **3.3.2** 스칼라 값 보간 (노드 → 버텍스)
- [ ] **3.3.3** 등치선 (isolines) 렌더링
- [ ] **3.3.4** 컨투어 레전드 UI
- [ ] **3.3.5** 범위 자동/수동 설정

### 3.4 단면 절단 (Section Cut)

```rust
pub struct SectionPlane {
    pub origin: Vec3,
    pub normal: Vec3,
    pub enabled: bool,
}

pub struct SectionCutResult {
    pub cap_mesh: Mesh,           // 절단면 메시
    pub visible_elements: BitVec, // 가시 요소 마스크
}
```

#### GPU 기반 단면 절단 알고리즘
```
1. Compute Shader에서 각 삼각형/사각형 테스트
2. 평면과 교차하는 엣지 계산
3. 새로운 캡 버텍스 생성
4. 인덱스 버퍼 재구성 (Indirect Draw)
```

#### 작업 항목
- [ ] **3.4.1** 단면 평면 정의 인터페이스
- [ ] **3.4.2** GPU 절단 컴퓨트 셰이더
- [ ] **3.4.3** 캡 메시 생성
- [ ] **3.4.4** 다중 단면 지원
- [ ] **3.4.5** 대화형 평면 조작 도구

### 3.5 성능 최적화

#### GPU-Driven Rendering
```rust
// Indirect Draw를 통한 GPU 컬링
pub struct DrawIndirectCommand {
    pub vertex_count: u32,
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}

// Compute shader에서 가시성 판정 후 Draw Command 생성
```

#### 작업 항목
- [ ] **3.5.1** 프러스텀 컬링 (Compute)
- [ ] **3.5.2** 오클루전 컬링 (Hi-Z)
- [ ] **3.5.3** LOD 시스템 구현
- [ ] **3.5.4** 인스턴스 렌더링
- [ ] **3.5.5** 버퍼 스트리밍 (대용량 모델)

---

## Phase 4: 뷰어 기능 구현 (Features)

### 4.1 카메라 시스템

```rust
pub struct Camera {
    pub mode: CameraMode,
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

pub enum CameraMode {
    Orbit { radius: f32, theta: f32, phi: f32 },
    Pan,
    Zoom,
    Walk,
}
```

#### 작업 항목
- [ ] **4.1.1** 오빗 카메라 (마우스 드래그)
- [ ] **4.1.2** 줌 (휠 스크롤)
- [ ] **4.1.3** 팬 (미들 클릭 드래그)
- [ ] **4.1.4** Fit All / View 저장/복원
- [ ] **4.1.5** 직교/원근 투영 전환

### 4.2 선택 및 피킹

```rust
pub enum SelectionMode {
    Single,
    Box,
    Polygon,
    All,
}

pub enum SelectionTarget {
    Node,
    Element,
    Part,
}
```

#### 작업 항목
- [ ] **4.2.1** GPU 피킹 (ID 버퍼 렌더링)
- [ ] **4.2.2** 박스 선택
- [ ] **4.2.3** 선택 하이라이트 렌더링
- [ ] **4.2.4** 선택 정보 표시 패널
- [ ] **4.2.5** 프로빙 (특정 위치 값 조회)

### 4.3 애니메이션

```rust
pub struct AnimationController {
    pub current_frame: usize,
    pub total_frames: usize,
    pub fps: f32,
    pub playing: bool,
    pub loop_mode: LoopMode,
}

pub enum LoopMode {
    Once,
    Loop,
    PingPong,
}
```

#### 작업 항목
- [ ] **4.3.1** 타임라인 컨트롤 UI
- [ ] **4.3.2** 프레임 보간 (부드러운 재생)
- [ ] **4.3.3** 프레임 캐싱 전략
- [ ] **4.3.4** 영상 내보내기 (MP4/GIF)
- [ ] **4.3.5** 키프레임 비교 모드

### 4.4 디스플레이 옵션

#### 작업 항목
- [ ] **4.4.1** 와이어프레임 표시 토글
- [ ] **4.4.2** 엣지 표시 (feature edges)
- [ ] **4.4.3** 노드/요소 ID 표시
- [ ] **4.4.4** 축 좌표계 표시
- [ ] **4.4.5** 투명도 조절
- [ ] **4.4.6** 파트별 가시성/색상

### 4.5 측정 도구

```rust
pub enum MeasurementTool {
    Distance { point_a: Vec3, point_b: Vec3 },
    Angle { points: [Vec3; 3] },
    Area { polygon: Vec<Vec3> },
    Volume { mesh: Mesh },
}
```

#### 작업 항목
- [ ] **4.5.1** 두 점 사이 거리 측정
- [ ] **4.5.2** 각도 측정
- [ ] **4.5.3** 면적 계산
- [ ] **4.5.4** 측정 결과 주석 표시
- [ ] **4.5.5** 측정 내역 저장

---

## Phase 5: 데스크톱 애플리케이션 (Desktop App)

### 5.1 Tauri + TypeScript 통합

#### 기술 스택

| 기술 | 용도 |
|------|------|
| **Tauri 2.0** | 데스크톱 프레임워크 |
| **TypeScript** | 프론트엔드 언어 |
| **React** | UI 프레임워크 (웹과 코드 공유) |
| **Rust** | 백엔드 (파싱, 렌더링) |

#### Tauri Command 예시 (Rust 백엔드)

```rust
// src-tauri/src/commands.rs
#[tauri::command]
async fn open_d3plot(path: String) -> Result<MeshInfo, String> {
    let parser = D3PlotParser::new(&path)?;
    let mesh = parser.parse()?;
    Ok(mesh.info())
}

#[tauri::command]
async fn set_contour_variable(variable: String) -> Result<(), String> {
    // 렌더 엔진에 컨투어 변수 설정
}
```

#### TypeScript 프론트엔드 호출

```typescript
// src/lib/tauri.ts
import { invoke } from '@tauri-apps/api/core';

export interface MeshInfo {
  nodeCount: number;
  elementCount: number;
  partCount: number;
  stateCount: number;
}

export async function openD3plot(path: string): Promise<MeshInfo> {
  return await invoke('open_d3plot', { path });
}

export async function setContourVariable(variable: string): Promise<void> {
  return await invoke('set_contour_variable', { variable });
}
```

#### 작업 항목

- [ ] **5.1.1** Tauri 2.0 + TypeScript 프로젝트 설정
- [ ] **5.1.2** 파일 열기/저장 다이얼로그
- [ ] **5.1.3** 메뉴 바 구성
- [ ] **5.1.4** 상태 관리 (Rust ↔ TypeScript)
- [ ] **5.1.5** 네이티브 GPU 표면 연결

### 5.2 UI 프레임워크 (React + TypeScript)

#### 데스크톱/웹 공유 컴포넌트 구조

```text
apps/desktop/
├── src-tauri/              # Rust 백엔드
│   ├── src/
│   │   ├── main.rs
│   │   ├── commands.rs     # Tauri 커맨드
│   │   └── render.rs       # GPU 렌더링
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                    # TypeScript 프론트엔드
│   ├── components/         # 웹과 공유 가능
│   │   ├── Viewport/
│   │   ├── Sidebar/
│   │   ├── Timeline/
│   │   └── Contour/
│   ├── hooks/
│   │   └── useTauri.ts     # Tauri 전용 훅
│   ├── App.tsx
│   └── main.tsx
├── package.json
├── tsconfig.json
└── vite.config.ts
```

#### 메인 레이아웃 (TypeScript)

```typescript
// src/App.tsx
import { useState } from 'react';
import { Viewport } from './components/Viewport';
import { Sidebar } from './components/Sidebar';
import { Timeline } from './components/Timeline';
import { useD3plot } from './hooks/useD3plot';

export function App() {
  const { mesh, states, loading } = useD3plot();
  const [currentFrame, setCurrentFrame] = useState(0);

  return (
    <div className="flex h-screen">
      {/* 사이드바 */}
      <Sidebar mesh={mesh} />

      {/* 메인 영역 */}
      <div className="flex-1 flex flex-col">
        {/* 뷰포트 */}
        <Viewport
          mesh={mesh}
          state={states?.[currentFrame]}
          className="flex-1"
        />

        {/* 타임라인 */}
        <Timeline
          totalFrames={states?.length ?? 0}
          currentFrame={currentFrame}
          onFrameChange={setCurrentFrame}
        />
      </div>
    </div>
  );
}
```

#### 작업 항목

- [ ] **5.2.1** 메인 레이아웃 구성 (React)
- [ ] **5.2.2** 파트 트리 뷰 컴포넌트
- [ ] **5.2.3** 속성 패널 컴포넌트
- [ ] **5.2.4** 컨투어 설정 패널
- [ ] **5.2.5** 단면 절단 패널
- [ ] **5.2.6** 애니메이션 타임라인
- [ ] **5.2.7** 다크/라이트 테마 (TailwindCSS)

### 5.3 데스크톱 전용 기능

#### 작업 항목
- [ ] **5.3.1** 최근 파일 목록
- [ ] **5.3.2** 세션 자동 저장/복원
- [ ] **5.3.3** 환경설정 저장
- [ ] **5.3.4** 키보드 단축키
- [ ] **5.3.5** 드래그 앤 드롭 파일 열기
- [ ] **5.3.6** 멀티 윈도우/탭 지원

---

## Phase 6: @koodyna/viewer 패키지 개발 (NPM Package)

> **핵심 목표**: 완결성 있는 React 컴포넌트 패키지로, 외부 프로젝트에서 `npm install @koodyna/viewer`로 즉시 사용 가능

### 6.1 패키지 구조 및 API 설계

#### 패키지 정보
```json
{
  "name": "@koodyna/viewer",
  "version": "0.1.0",
  "description": "High-performance LS-DYNA d3plot viewer component for React",
  "main": "dist/index.js",
  "module": "dist/index.mjs",
  "types": "dist/index.d.ts",
  "exports": {
    ".": {
      "import": "./dist/index.mjs",
      "require": "./dist/index.js",
      "types": "./dist/index.d.ts"
    },
    "./styles.css": "./dist/styles.css"
  },
  "peerDependencies": {
    "react": ">=18.0.0",
    "react-dom": ">=18.0.0"
  }
}
```

#### 메인 컴포넌트 API
```typescript
// packages/viewer/src/D3plotViewer.tsx

export interface D3plotViewerProps {
  // === 데이터 소스 (3가지 방식 지원) ===
  source: File | string | ArrayBuffer;  // File객체, URL, 또는 버퍼

  // === 뷰어 설정 ===
  width?: string | number;      // 기본값: '100%'
  height?: string | number;     // 기본값: '100%'
  theme?: 'light' | 'dark';     // 기본값: 'dark'

  // === 컨투어 설정 ===
  contourVariable?: ContourVariable;
  colorMap?: ColorMapType;
  contourRange?: { min: number; max: number } | 'auto';

  // === 단면 절단 ===
  sectionPlanes?: SectionPlane[];

  // === 애니메이션 ===
  initialFrame?: number;
  autoPlay?: boolean;
  fps?: number;

  // === UI 옵션 ===
  showToolbar?: boolean;        // 기본값: true
  showTimeline?: boolean;       // 기본값: true
  showPartTree?: boolean;       // 기본값: true
  showContourPanel?: boolean;   // 기본값: true
  showColorLegend?: boolean;    // 기본값: true

  // === 콜백 ===
  onLoad?: (info: MeshInfo) => void;
  onError?: (error: Error) => void;
  onFrameChange?: (frame: number, time: number) => void;
  onPartSelect?: (partId: number) => void;
  onNodeSelect?: (nodeId: number, position: [number, number, number]) => void;
}

export type ContourVariable =
  | 'displacement_x' | 'displacement_y' | 'displacement_z' | 'displacement_mag'
  | 'velocity_x' | 'velocity_y' | 'velocity_z' | 'velocity_mag'
  | 'stress_xx' | 'stress_yy' | 'stress_zz' | 'stress_xy' | 'stress_yz' | 'stress_zx'
  | 'von_mises_stress' | 'principal_stress_1' | 'principal_stress_2' | 'principal_stress_3'
  | 'plastic_strain' | 'effective_strain';

export type ColorMapType = 'jet' | 'viridis' | 'plasma' | 'rainbow' | 'coolwarm' | 'grayscale';

export interface SectionPlane {
  origin: [number, number, number];
  normal: [number, number, number];
  enabled: boolean;
}
```

#### Export 목록
```typescript
// packages/viewer/src/index.ts

// 메인 컴포넌트
export { D3plotViewer } from './D3plotViewer';
export type { D3plotViewerProps, ContourVariable, ColorMapType, SectionPlane } from './D3plotViewer';

// 개별 컴포넌트 (커스텀 레이아웃용)
export { Viewport } from './components/Viewport';
export { ContourPanel } from './components/ContourPanel';
export { PartTree } from './components/PartTree';
export { Timeline } from './components/Timeline';
export { SectionPanel } from './components/SectionPanel';
export { ColorLegend } from './components/ColorLegend';
export { Toolbar } from './components/Toolbar';

// 훅 (프로그래매틱 제어용)
export { useD3plot } from './hooks/useD3plot';
export { useViewer } from './hooks/useViewer';
export { useContour } from './hooks/useContour';
export { useAnimation } from './hooks/useAnimation';
export { useCamera } from './hooks/useCamera';

// 로더 (데이터 소스별)
export { loadFromFile } from './loaders/FileLoader';
export { loadFromUrl } from './loaders/UrlLoader';
export { loadFromBuffer } from './loaders/BufferLoader';

// 타입
export type { MeshInfo, PartInfo, StateInfo, NodeData, ElementData } from './types';
```

### 6.2 데이터 로더 구현

#### 다중 소스 지원
```typescript
// packages/viewer/src/loaders/index.ts

export type DataSource = File | string | ArrayBuffer;

export async function loadD3plot(source: DataSource): Promise<D3plotData> {
  // URL인 경우
  if (typeof source === 'string') {
    return await loadFromUrl(source);
  }

  // File 객체인 경우
  if (source instanceof File) {
    return await loadFromFile(source);
  }

  // ArrayBuffer인 경우
  if (source instanceof ArrayBuffer) {
    return await loadFromBuffer(source);
  }

  throw new Error('Unsupported data source type');
}
```

#### URL 로더 (fetch + 스트리밍)
```typescript
// packages/viewer/src/loaders/UrlLoader.ts

export async function loadFromUrl(
  url: string,
  onProgress?: (loaded: number, total: number) => void
): Promise<D3plotData> {
  const response = await fetch(url);

  if (!response.ok) {
    throw new Error(`Failed to fetch: ${response.status}`);
  }

  const contentLength = response.headers.get('Content-Length');
  const total = contentLength ? parseInt(contentLength) : 0;

  const reader = response.body!.getReader();
  const chunks: Uint8Array[] = [];
  let loaded = 0;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;

    chunks.push(value);
    loaded += value.length;
    onProgress?.(loaded, total);
  }

  // 청크들을 하나의 버퍼로 합치기
  const buffer = new Uint8Array(loaded);
  let offset = 0;
  for (const chunk of chunks) {
    buffer.set(chunk, offset);
    offset += chunk.length;
  }

  // WASM 파서로 전달
  return await parseD3plot(buffer.buffer);
}
```

#### 작업 항목
- [ ] **6.2.1** FileLoader 구현 (File API)
- [ ] **6.2.2** UrlLoader 구현 (fetch + streaming)
- [ ] **6.2.3** BufferLoader 구현 (ArrayBuffer)
- [ ] **6.2.4** 프로그레스 콜백 지원
- [ ] **6.2.5** 에러 핸들링 및 재시도 로직
- [ ] **6.2.6** 파일 패밀리 자동 감지 (d3plot01, 02...)

### 6.3 WASM 통합

```bash
# wasm-pack 빌드 명령
wasm-pack build --target web --release crates/koodyna-wasm -d ../packages/viewer/src/wasm/pkg
```

#### WASM 바인딩 타입
```typescript
// packages/viewer/src/wasm/bindings.ts

import init, {
  D3plotReader as WasmReader,
  Mesh as WasmMesh,
} from './pkg/koodyna_wasm';

let initialized = false;

export async function initWasm(): Promise<void> {
  if (initialized) return;
  await init();
  initialized = true;
}

export async function parseD3plot(buffer: ArrayBuffer): Promise<D3plotData> {
  await initWasm();

  const reader = new WasmReader(new Uint8Array(buffer));
  const mesh = reader.readMesh();
  const states = reader.readAllStates();

  return {
    mesh: {
      nodes: mesh.getNodes(),           // Float32Array
      elements: mesh.getElements(),     // Uint32Array
      parts: mesh.getParts(),           // PartInfo[]
      nodeCount: mesh.getNodeCount(),
      elementCount: mesh.getElementCount(),
    },
    states: states.map(s => ({
      time: s.getTime(),
      displacement: s.getDisplacement(),
      stress: s.getStress(),
      strain: s.getStrain(),
    })),
  };
}
```

#### 작업 항목
- [ ] **6.3.1** WASM 바인딩 작성 (wasm-bindgen)
- [ ] **6.3.2** TypeScript 타입 자동 생성
- [ ] **6.3.3** WASM 초기화 및 캐싱
- [ ] **6.3.4** Web Worker에서 파싱 (UI 블로킹 방지)
- [ ] **6.3.5** 메모리 관리 (대용량 파일)

### 6.4 WebGPU 렌더링

#### WebGPU 훅
```typescript
// packages/viewer/src/hooks/useWebGPU.ts

export function useWebGPU(canvasRef: React.RefObject<HTMLCanvasElement>) {
  const [renderer, setRenderer] = useState<WebGPURenderer | null>(null);
  const [supported, setSupported] = useState<boolean | null>(null);

  useEffect(() => {
    async function init() {
      if (!navigator.gpu) {
        setSupported(false);
        console.warn('WebGPU not supported, falling back to WebGL2');
        return;
      }

      const adapter = await navigator.gpu.requestAdapter();
      if (!adapter) {
        setSupported(false);
        return;
      }

      const device = await adapter.requestDevice();
      const canvas = canvasRef.current!;
      const context = canvas.getContext('webgpu')!;

      context.configure({
        device,
        format: navigator.gpu.getPreferredCanvasFormat(),
        alphaMode: 'premultiplied',
      });

      setRenderer(new WebGPURenderer(device, context));
      setSupported(true);
    }

    init();
  }, [canvasRef]);

  return { renderer, supported };
}
```

#### 작업 항목
- [ ] **6.4.1** WebGPU 컨텍스트 초기화
- [ ] **6.4.2** WebGL2 폴백 구현
- [ ] **6.4.3** 캔버스 리사이즈 처리
- [ ] **6.4.4** 렌더러 추상화 (WebGPU/WebGL 공통 인터페이스)

### 6.5 UI 컴포넌트

#### 컴포넌트 목록
| 컴포넌트 | 기능 |
|----------|------|
| `<Viewport />` | WebGPU 캔버스, 카메라 컨트롤 |
| `<ContourPanel />` | 컨투어 변수/컬러맵 선택 |
| `<PartTree />` | 파트 목록, 가시성 토글 |
| `<Timeline />` | 프레임 슬라이더, 재생 컨트롤 |
| `<SectionPanel />` | 단면 평면 설정 |
| `<ColorLegend />` | 컬러바 + 값 범위 |
| `<Toolbar />` | 뷰 모드, 캡처, 설정 |

#### 작업 항목
- [ ] **6.5.1** Viewport 컴포넌트 (카메라 orbit/pan/zoom)
- [ ] **6.5.2** ContourPanel 컴포넌트
- [ ] **6.5.3** PartTree 컴포넌트 (체크박스 트리)
- [ ] **6.5.4** Timeline 컴포넌트 (재생/일시정지/프레임 이동)
- [ ] **6.5.5** SectionPanel 컴포넌트
- [ ] **6.5.6** ColorLegend 컴포넌트
- [ ] **6.5.7** Toolbar 컴포넌트
- [ ] **6.5.8** 다크/라이트 테마 지원

### 6.6 패키지 빌드 및 배포

#### Vite 라이브러리 빌드 설정
```typescript
// packages/viewer/vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import dts from 'vite-plugin-dts';

export default defineConfig({
  plugins: [
    react(),
    dts({ insertTypesEntry: true }),
  ],
  build: {
    lib: {
      entry: 'src/index.ts',
      name: 'KoodynaViewer',
      formats: ['es', 'cjs'],
      fileName: (format) => `index.${format === 'es' ? 'mjs' : 'js'}`,
    },
    rollupOptions: {
      external: ['react', 'react-dom'],
      output: {
        globals: {
          react: 'React',
          'react-dom': 'ReactDOM',
        },
      },
    },
  },
});
```

#### 작업 항목
- [ ] **6.6.1** Vite 라이브러리 빌드 설정
- [ ] **6.6.2** TypeScript 타입 번들링
- [ ] **6.6.3** CSS 번들링 (TailwindCSS purge)
- [ ] **6.6.4** WASM 파일 포함
- [ ] **6.6.5** npm 퍼블리시 설정
- [ ] **6.6.6** README.md 및 문서화

---

## Phase 7: 앱 개발 (Desktop & Web Demo)

> **Note**: 앱은 `@koodyna/viewer` 패키지를 사용하는 Thin Wrapper로 구현

### 7.1 웹 데모 사이트 (apps/web)

```typescript
// apps/web/src/App.tsx
import { useState, useCallback } from 'react';
import { D3plotViewer } from '@koodyna/viewer';
import '@koodyna/viewer/styles.css';

export function App() {
  const [source, setSource] = useState<File | string | null>(null);

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    const file = e.dataTransfer.files[0];
    if (file) setSource(file);
  }, []);

  const handleUrlSubmit = useCallback((url: string) => {
    setSource(url);
  }, []);

  return (
    <div className="h-screen flex flex-col">
      <header className="p-4 bg-gray-800 text-white">
        <h1>KooDynaViewer Demo</h1>
        <input
          type="text"
          placeholder="Enter d3plot URL..."
          onKeyDown={(e) => e.key === 'Enter' && handleUrlSubmit(e.currentTarget.value)}
        />
      </header>

      <main
        className="flex-1"
        onDrop={handleDrop}
        onDragOver={(e) => e.preventDefault()}
      >
        {source ? (
          <D3plotViewer
            source={source}
            onLoad={(info) => console.log('Loaded:', info)}
            onError={(err) => console.error('Error:', err)}
          />
        ) : (
          <div className="flex items-center justify-center h-full">
            <p>Drop d3plot file or enter URL above</p>
          </div>
        )}
      </main>
    </div>
  );
}
```

#### 작업 항목

- [ ] **7.1.1** 기본 레이아웃 (헤더 + 뷰어)
- [ ] **7.1.2** 파일 드래그 앤 드롭
- [ ] **7.1.3** URL 입력 지원
- [ ] **7.1.4** 샘플 파일 목록
- [ ] **7.1.5** GitHub Pages 배포

### 7.2 데스크톱 앱 (apps/desktop - Tauri)

```typescript
// apps/desktop/src/App.tsx
import { useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { D3plotViewer } from '@koodyna/viewer';
import '@koodyna/viewer/styles.css';

export function App() {
  const [filePath, setFilePath] = useState<string | null>(null);

  const handleOpenFile = async () => {
    const selected = await open({
      filters: [{ name: 'd3plot', extensions: ['d3plot', 'd3plot*'] }],
    });
    if (selected) setFilePath(selected as string);
  };

  return (
    <div className="h-screen flex flex-col">
      <header className="p-2 bg-gray-100 border-b">
        <button onClick={handleOpenFile}>Open File</button>
      </header>

      <main className="flex-1">
        {filePath ? (
          <D3plotViewer source={filePath} />
        ) : (
          <p className="text-center mt-20">Open a d3plot file to begin</p>
        )}
      </main>
    </div>
  );
}
```

#### 작업 항목

- [ ] **7.2.1** Tauri 2.0 프로젝트 설정
- [ ] **7.2.2** 파일 열기 다이얼로그
- [ ] **7.2.3** 최근 파일 목록
- [ ] **7.2.4** 메뉴 바 (File, View, Help)
- [ ] **7.2.5** 키보드 단축키 (Ctrl+O, Ctrl+Q 등)
- [ ] **7.2.6** 크로스 플랫폼 빌드 (Linux, Windows, macOS)

---

## Phase 8: 고급 기능 (Advanced)

### 8.1 대용량 모델 처리

#### Out-of-Core 렌더링
```rust
pub struct LODManager {
    levels: Vec<MeshLOD>,
    visible_tiles: HashSet<TileId>,
    streaming_queue: PriorityQueue<TileId>,
}

pub struct MeshLOD {
    pub level: u32,
    pub vertex_count: usize,
    pub error_metric: f32,
}
```

#### 작업 항목
- [ ] **7.1.1** 메시 단순화 알고리즘 (QEM)
- [ ] **7.1.2** 타일 기반 스트리밍
- [ ] **7.1.3** 프로그레시브 로딩 UI
- [ ] **7.1.4** 메모리 사용량 모니터링
- [ ] **7.1.5** 디스크 캐시 시스템

### 8.2 병렬 처리

```rust
use rayon::prelude::*;

// CPU 병렬 처리
fn compute_normals_parallel(mesh: &mut Mesh) {
    mesh.normals.par_iter_mut()
        .zip(mesh.faces.par_iter())
        .for_each(|(normal, face)| {
            *normal = calculate_face_normal(face);
        });
}
```

#### 작업 항목
- [ ] **7.2.1** 파싱 병렬화
- [ ] **7.2.2** 법선 계산 병렬화
- [ ] **7.2.3** 컨투어 값 계산 병렬화
- [ ] **7.2.4** GPU 컴퓨트 셰이더 최적화
- [ ] **7.2.5** 비동기 파일 로딩

### 8.3 데이터 내보내기

#### 작업 항목
- [ ] **7.3.1** 이미지 캡처 (PNG, JPG)
- [ ] **7.3.2** 영상 내보내기 (WebM, MP4)
- [ ] **7.3.3** 3D 형상 내보내기 (STL, OBJ, glTF)
- [ ] **7.3.4** CSV 데이터 내보내기
- [ ] **7.3.5** 보고서 생성 (PDF)

### 8.4 확장 기능

#### 작업 항목
- [ ] **7.4.1** 플롯 차트 (시간 히스토리)
- [ ] **7.4.2** 벡터 필드 시각화
- [ ] **7.4.3** 입자 시각화 (SPH)
- [ ] **7.4.4** 접촉면 시각화
- [ ] **7.4.5** 사용자 정의 함수

---

## Phase 9: 테스트 및 최적화 (QA)

### 9.1 테스트 전략

```rust
// 단위 테스트
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d3plot_parse_header() {
        let parser = D3PlotParser::new("tests/data/sample.d3plot").unwrap();
        assert_eq!(parser.header.ndim, 3);
    }
}

// 통합 테스트
#[test]
fn test_full_render_pipeline() {
    let mesh = load_test_mesh();
    let renderer = Renderer::new_headless();
    let image = renderer.render(&mesh);
    assert_snapshot!(image);
}
```

#### 작업 항목
- [ ] **8.1.1** 파서 단위 테스트
- [ ] **8.1.2** 렌더링 스냅샷 테스트
- [ ] **8.1.3** UI 인터랙션 테스트
- [ ] **8.1.4** 크로스 플랫폼 CI 테스트
- [ ] **8.1.5** WASM 테스트

### 9.2 성능 벤치마크

```rust
// Criterion 벤치마크
use criterion::{criterion_group, criterion_main, Criterion};

fn benchmark_d3plot_parse(c: &mut Criterion) {
    c.bench_function("parse_1m_elements", |b| {
        b.iter(|| {
            D3PlotParser::new("tests/data/large.d3plot")
                .unwrap()
                .parse()
                .unwrap()
        })
    });
}
```

#### 성능 목표
| 메트릭 | PyVista | KooDynaViewer 목표 |
|--------|---------|-------------------|
| 1M 요소 로딩 | ~30초 | <3초 |
| 1M 요소 렌더링 FPS | ~10 FPS | >60 FPS |
| 메모리 사용량 | ~2GB | <500MB |
| 컨투어 업데이트 | ~2초 | <0.1초 |

#### 작업 항목
- [ ] **8.2.1** 파싱 성능 벤치마크
- [ ] **8.2.2** 렌더링 FPS 벤치마크
- [ ] **8.2.3** 메모리 프로파일링
- [ ] **8.2.4** GPU 프로파일링
- [ ] **8.2.5** PyVista 비교 테스트

### 9.3 최적화 이터레이션

#### 작업 항목
- [ ] **8.3.1** 핫스팟 식별 (flamegraph)
- [ ] **8.3.2** SIMD 최적화 (std::simd)
- [ ] **8.3.3** 캐시 친화적 데이터 레이아웃
- [ ] **8.3.4** GPU 병목 해결
- [ ] **8.3.5** 메모리 할당 최소화

---

## Phase 10: 배포 및 문서화 (Release)

### 10.1 빌드 및 패키징

#### 작업 항목
- [ ] **9.1.1** 크로스 컴파일 설정 (Linux, Windows, macOS)
- [ ] **9.1.2** 코드 서명
- [ ] **9.1.3** 인스톨러 생성 (NSIS, DMG, AppImage)
- [ ] **9.1.4** 자동 업데이트 시스템
- [ ] **9.1.5** 버전 관리 전략

### 10.2 웹 배포

#### 작업 항목
- [ ] **9.2.1** CDN 배포 (Cloudflare/AWS)
- [ ] **9.2.2** Docker 이미지 빌드
- [ ] **9.2.3** Kubernetes 배포 설정
- [ ] **9.2.4** 모니터링 설정
- [ ] **9.2.5** SSL/HTTPS 설정

### 10.3 문서화

#### 작업 항목
- [ ] **9.3.1** API 문서 (rustdoc)
- [ ] **9.3.2** 사용자 가이드
- [ ] **9.3.3** 개발자 가이드
- [ ] **9.3.4** 튜토리얼 영상
- [ ] **9.3.5** 예제 코드

---

## Apptainer 개발 환경 상세 설정

### koodyna.def (Apptainer Definition)

```singularity
Bootstrap: docker
From: ubuntu:22.04

%labels
    Author KooPark
    Version 1.0.0
    Description KooDynaViewer Development Environment

%environment
    export PATH="/root/.cargo/bin:$PATH"
    export VULKAN_SDK="/opt/vulkan/1.3.x"
    export PATH="$VULKAN_SDK/bin:$PATH"
    export LD_LIBRARY_PATH="$VULKAN_SDK/lib:$LD_LIBRARY_PATH"
    export VK_LAYER_PATH="$VULKAN_SDK/share/vulkan/explicit_layer.d"

%post
    # 기본 패키지
    apt-get update && apt-get install -y \
        build-essential \
        cmake \
        git \
        curl \
        wget \
        pkg-config \
        libssl-dev \
        libxcb1-dev \
        libxcb-render0-dev \
        libxcb-shape0-dev \
        libxcb-xfixes0-dev \
        libxkbcommon-dev \
        libwayland-dev \
        libgtk-3-dev \
        libwebkit2gtk-4.0-dev \
        libappindicator3-dev \
        librsvg2-dev \
        patchelf

    # Vulkan SDK
    wget -qO - https://packages.lunarg.com/lunarg-signing-key-pub.asc | apt-key add -
    wget -qO /etc/apt/sources.list.d/lunarg-vulkan-1.3.x-jammy.list \
        https://packages.lunarg.com/vulkan/1.3.x/lunarg-vulkan-1.3.x-jammy.list
    apt-get update && apt-get install -y vulkan-sdk

    # Rust
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    . "$HOME/.cargo/env"
    rustup target add wasm32-unknown-unknown
    rustup component add clippy rustfmt

    # WASM 도구
    cargo install wasm-pack trunk wasm-bindgen-cli

    # Node.js (Tauri 빌드용)
    curl -fsSL https://deb.nodesource.com/setup_20.x | bash -
    apt-get install -y nodejs

    # 추가 Rust 도구
    cargo install cargo-watch cargo-criterion

%runscript
    echo "KooDynaViewer Development Environment"
    echo "Vulkan SDK: $VULKAN_SDK"
    echo "Rust: $(rustc --version)"
    exec "$@"
```

### 개발 워크플로우

```bash
# 1. 컨테이너 빌드
apptainer build koodyna.sif container/koodyna.def

# 2. 개발 셸 진입
apptainer shell --nv koodyna.sif  # --nv: NVIDIA GPU 패스스루

# 3. 빌드 명령
cargo build --release

# 4. 테스트
cargo test

# 5. 벤치마크
cargo bench

# 6. WASM 빌드
wasm-pack build --target web crates/koodyna-wasm

# 7. 데스크톱 앱 빌드
cd apps/desktop && npm run tauri build
```

---

## 성능 비교 전략 (vs PyVista/OpenGL)

### Vulkan/WebGPU가 OpenGL보다 빠른 이유

1. **명시적 메모리 관리**: 드라이버 오버헤드 제거
2. **멀티스레드 커맨드 버퍼**: CPU 병렬 처리
3. **파이프라인 상태 캐싱**: 상태 변경 비용 최소화
4. **GPU-Driven 렌더링**: 드로우 콜 오버헤드 제거

### 예상 성능 향상 포인트

| 영역 | 기존 (PyVista/VTK) | KooDynaViewer |
|------|-------------------|---------------|
| 파일 파싱 | Python + VTK 오버헤드 | Zero-copy Rust 파싱 |
| 데이터 전송 | NumPy → VTK → GPU | 직접 GPU 버퍼 |
| 렌더 루프 | OpenGL 상태 기계 | Vulkan 파이프라인 |
| 컬링 | CPU frustum culling | GPU compute culling |
| 컨투어 | CPU 보간 + 재업로드 | GPU 컴퓨트 셰이더 |

---

## 마일스톤 요약

| Phase | 이름 | 핵심 산출물 |
|-------|------|-------------|
| 1 | Foundation | 개발환경, 프로젝트 구조, pnpm workspace |
| 2 | Parser | d3plot 파서 (C++ 포팅) |
| 3 | Rendering | wgpu 렌더 엔진, 컨투어, 단면 |
| 4 | Features | 카메라, 선택, 애니메이션, 측정 |
| 5 | Desktop Core | Tauri 백엔드 (Rust) |
| 6 | **@koodyna/viewer** | **NPM 패키지 (핵심!)** - React 컴포넌트, 로더, WebGPU |
| 7 | Apps | 웹 데모 + 데스크톱 앱 (Thin Wrapper) |
| 8 | Advanced | 대용량 처리, 병렬화, 내보내기 |
| 9 | QA | 테스트, 벤치마크, 최적화 |
| 10 | Release | 배포, 문서화, npm publish |

### 핵심 산출물 우선순위

```text
┌─────────────────────────────────────────────────────────────┐
│  1. @koodyna/viewer (NPM Package)                           │
│     └── 가장 중요! 다른 프로젝트에서 재사용 가능한 컴포넌트     │
├─────────────────────────────────────────────────────────────┤
│  2. koodyna-wasm (Rust → WASM)                              │
│     └── 파서 + 렌더러의 WASM 빌드                            │
├─────────────────────────────────────────────────────────────┤
│  3. apps/web, apps/desktop                                  │
│     └── @koodyna/viewer를 사용하는 데모 앱                   │
└─────────────────────────────────────────────────────────────┘
```

---

## 다음 단계 (즉시 실행 가능)

### Step 1: Rust 프로젝트 초기화

```bash
# 1. 디렉토리 구조 생성
mkdir -p crates/{koodyna-core,koodyna-parser,koodyna-render,koodyna-wasm}
mkdir -p apps/{desktop/src-tauri,desktop/src,web/src}
mkdir -p packages/ui-components/src
mkdir -p container tests/data docs

# 2. Cargo workspace 생성
cat > Cargo.toml << 'EOF'
[workspace]
resolver = "2"
members = [
    "crates/koodyna-core",
    "crates/koodyna-parser",
    "crates/koodyna-render",
    "crates/koodyna-wasm",
    "apps/desktop/src-tauri",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"
repository = "https://github.com/koopark/KooDynaViewer"

[workspace.dependencies]
wgpu = "23"
bytemuck = { version = "1.14", features = ["derive"] }
glam = "0.29"
rayon = "1.8"
memmap2 = "0.9"
tracing = "0.1"
thiserror = "2"
byteorder = "1.5"
EOF
```

### Step 2: TypeScript/pnpm 워크스페이스 설정

```bash
# 3. pnpm 워크스페이스 설정
cat > pnpm-workspace.yaml << 'EOF'
packages:
  - 'apps/*'
  - 'packages/*'
EOF

# 4. 루트 package.json
cat > package.json << 'EOF'
{
  "name": "koodyna-viewer",
  "private": true,
  "scripts": {
    "dev:web": "pnpm --filter @koodyna/web dev",
    "dev:desktop": "pnpm --filter @koodyna/desktop dev",
    "build:web": "pnpm --filter @koodyna/web build",
    "build:desktop": "pnpm --filter @koodyna/desktop build",
    "build:wasm": "wasm-pack build --target web crates/koodyna-wasm"
  },
  "devDependencies": {
    "typescript": "^5.3.0"
  }
}
EOF

# 5. 웹 앱 package.json
cat > apps/web/package.json << 'EOF'
{
  "name": "@koodyna/web",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview"
  },
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "zustand": "^4.4.0"
  },
  "devDependencies": {
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0",
    "@vitejs/plugin-react": "^4.2.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "tailwindcss": "^3.4.0",
    "typescript": "^5.3.0",
    "vite": "^5.0.0"
  }
}
EOF

# 6. 데스크톱 앱 package.json
cat > apps/desktop/package.json << 'EOF'
{
  "name": "@koodyna/desktop",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "tauri dev",
    "build": "tauri build"
  },
  "dependencies": {
    "@tauri-apps/api": "^2.0.0",
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "zustand": "^4.4.0"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.0.0",
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0",
    "@vitejs/plugin-react": "^4.2.0",
    "autoprefixer": "^10.4.0",
    "postcss": "^8.4.0",
    "tailwindcss": "^3.4.0",
    "typescript": "^5.3.0",
    "vite": "^5.0.0"
  }
}
EOF
```

### Step 3: C++ 레퍼런스 기반 Rust 파서 포팅 시작

```bash
# 7. koodyna-parser 초기 구조
mkdir -p crates/koodyna-parser/src/d3plot

cat > crates/koodyna-parser/Cargo.toml << 'EOF'
[package]
name = "koodyna-parser"
version.workspace = true
edition.workspace = true

[dependencies]
byteorder = { workspace = true }
memmap2 = { workspace = true }
thiserror = { workspace = true }
EOF

# 8. binary.rs 스켈레톤 (BinaryReader 포팅)
cat > crates/koodyna-parser/src/binary.rs << 'EOF'
//! Binary file reader - ported from references_cpp/core/BinaryReader.cpp

use byteorder::{LittleEndian, BigEndian, ReadBytesExt};
use std::io::{self, Read, Seek, SeekFrom};
use std::fs::File;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Endian {
    Little,
    Big,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Precision {
    Single,  // 4 bytes
    Double,  // 8 bytes
}

pub struct BinaryReader {
    file: File,
    pub endian: Endian,
    pub precision: Precision,
    pub word_size: usize,
}

impl BinaryReader {
    pub fn open(path: &str) -> io::Result<Self> {
        let file = File::open(path)?;
        let mut reader = Self {
            file,
            endian: Endian::Little,
            precision: Precision::Single,
            word_size: 4,
        };
        reader.detect_format()?;
        Ok(reader)
    }

    /// Detect file format by reading version at word 14
    /// Ported from BinaryReader::detect_format()
    fn detect_format(&mut self) -> io::Result<()> {
        // TODO: Implement format detection logic from C++
        // Try single/little, single/big, double/little, double/big
        Ok(())
    }

    pub fn read_i32(&mut self, word_address: usize) -> io::Result<i32> {
        let byte_offset = word_address * self.word_size;
        self.file.seek(SeekFrom::Start(byte_offset as u64))?;
        match self.endian {
            Endian::Little => self.file.read_i32::<LittleEndian>(),
            Endian::Big => self.file.read_i32::<BigEndian>(),
        }
    }

    // TODO: Add read_f32, read_f64, read_array methods
}
EOF

echo "프로젝트 초기화 완료!"
echo "다음 단계: C++ 레퍼런스 코드를 참고하여 Rust 파서 구현"
```

---

## 변경 이력

| 날짜 | 변경 내용 |
|------|-----------|
| 2024-11-25 | 초기 계획 작성 |
| 2024-11-25 | C++ 레퍼런스 코드 포팅 전략 추가 |
| 2024-11-25 | TypeScript 기반 프론트엔드로 변경 (React + TS) |
| 2024-11-25 | **@koodyna/viewer** 패키지 중심 아키텍처로 재구성 |
| 2024-11-25 | 데이터 로더 (File, URL, ArrayBuffer) 지원 추가 |
| 2024-11-25 | keyword 파서 제외 (향후 별도 Phase로 연기) |
| 2024-11-25 | Phase 재정리 (총 10개 Phase) |

---

*이 계획은 피드백에 따라 지속적으로 업데이트됩니다.*
