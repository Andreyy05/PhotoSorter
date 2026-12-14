<div align="center">
  <img src="./src-tauri/icons/icon.png" alt="PhotoSorter Logo" width="76" height="76" />
  <h1>PhotoSorter</h1>
  <p><strong>100% Offline Desktop Media Organizer, Safe Renamer &amp; Duplicate Inspector</strong></p>
  <p>
    <img src="https://img.shields.io/badge/Tauri-2.x-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/Rust-1.99-000000?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/React-19.1-20232A?style=flat-square&logo=react&logoColor=61DAFB" alt="React 19" />
    <img src="https://img.shields.io/badge/TypeScript-5.8-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript" />
    <img src="https://img.shields.io/badge/Offline-Zero%20Telemetry-22C55E?style=flat-square" alt="Offline Zero Telemetry" />
    <img src="https://img.shields.io/badge/Platform-Windows%20Desktop-0078D4?style=flat-square&logo=windows" alt="Windows Desktop" />
  </p>
  <p>
    <a href="#key-features">Features</a> •
    <a href="#date-resolution-priority">Date Resolution</a> •
    <a href="#rule-based-categorization">Categorization</a> •
    <a href="#naming-template-tokens">Naming Tokens</a> •
    <a href="#architecture">Architecture</a> •
    <a href="#quick-start--build">Build &amp; Run</a> •
    <a href="#testing">Testing</a>
  </p>
</div>

---

**PhotoSorter** is a fast, 100% offline desktop application built with **Tauri 2 (Rust)** and **React + TypeScript** for organizing large, messy photo and video archives (5,000+ files) — including camera RAW+JPEG pairs (e.g., Canon EOS 550D `.CR2` + `.JPG`), `.xmp` sidecars, phone screenshots, and social/Snapchat saves.

No network calls. No telemetry. Originals are never modified unless you explicitly opt in to In-Place mode.

---

## Key Features

- **Safe-by-Default Workflow**
  - **Mandatory Dry-Run Preview**: Scans and displays `Old Name → New Name → Date Source → Category → Collision Status` before a single byte is written.
  - **Default Mode = Copy to Output Folder**: Leaves all original files completely untouched.
  - **Opt-In In-Place Rename with JSON Undo**: Writes a `.photosorter_undo_<timestamp>.json` rollback log *before* renaming any file, allowing one-click exact restoration.
- **High-Performance Parallel Scanning (5,000+ Files)**
  - Uses `walkdir` + `rayon` on a background thread with real-time `scan-progress` events and an instant **Cancel** button (`AtomicBool`).
  - Reads image dimensions from headers (`imagesize`) without decoding full pixel buffers.
- **RAW + JPEG Pairs & `.xmp` Sidecars**
  - Automatically groups files sharing the same directory and stem (e.g., `IMG_4521.CR2` + `IMG_4521.JPG` + `IMG_4521.xmp`) so pairs and sidecars always receive identical target stems and collision suffixes.
- **Deterministic Collision Handling (Windows-Safe)**
  - Case-insensitive target tracking with deterministic `_001`, `_002`, ... suffixes and automatic sanitization of illegal Windows filename characters (`< > : " / \ | ? *`) and reserved names (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`).
- **Content-Hash Duplicate Detection (`blake3`)**
  - Computes streaming `blake3` hashes to list exact duplicate files for manual review — **never deletes anything automatically**.
- **CSV Export**
  - Exports the full dry-run change plan (`old_path`, `new_path`, `date_source`, `low_confidence`, `category`, `collision`, `blake3_hash`) to `.csv`.

---

## Date Resolution Priority

Each media group resolves its timestamp through a strict 4-tier priority chain and records which source was used:

| Priority | Source | Confidence | Notes |
| :---: | :--- | :---: | :--- |
| **1** | **EXIF `DateTimeOriginal`** | High | Read via `kamadak-exif`; optional `exiftool` CLI fallback for RAW/video if installed |
| **2** | **Filename Regex** | High | Configurable rules (`Screenshot_YYYYMMDD-HHMMSS`, `IMG_...`, `PXL_...`, `Snapchat-...`, etc.) |
| **3** | **File Modified Time** | Low ⚠️ | Displays a low-confidence warning badge in the preview table |
| **4** | **File Created Time** | Low ⚠️ | Displays a low-confidence warning badge in the preview table |

---

## Rule-Based Categorization

Categories are driven by an editable **TOML/JSON** rule configuration (`Load Config`, `Save Config`, or inline JSON editor):

- `raw` — RAW camera extensions (`.cr2`, `.cr3`, `.nef`, `.arw`, `.dng`, `.orf`, `.rw2`, `.raf`)
- `video` — Video extensions (`.mp4`, `.mov`, `.avi`, `.mkv`, `.mts`, `.m4v`, `.3gp`, `.webm`)
- `screenshot` — Filename patterns (`Screenshot_*`, `Snimek*`, ...) **or** resolution matching common device screen sizes
- `snapchat` — Social/Snapchat filename patterns (`Snapchat-*`, `received_*`, `FB_IMG_*`, `IMG-*-WA*`) **or** missing EXIF with typical social dimensions
- `camera_photo` — Contains EXIF `Make` or `Model`
- `other` — Fallback for everything else

---

## Naming Template Tokens

Build custom output filenames with live sample preview:

| Token | Description | Example Output |
| :--- | :--- | :--- |
| `{date:%Y-%m-%d}` | Formatted date (`chrono` strftime) | `2024-06-15` |
| `{time:%H-%M-%S}` | Formatted time (`chrono` strftime) | `10-20-30` |
| `{category}` | Classified category token | `camera`, `screenshot`, `raw` |
| `{camera}` | Sanitized EXIF Make/Model | `Canon_EOS_550D` |
| `{index:04}` | Zero-padded group index | `0001` |
| `{orig}` | Original filename stem | `IMG_4521` |

Default template: `{date:%Y-%m-%d}_{time:%H-%M-%S}_{category}_{orig}`

---

## Architecture

```text
PhotoSorter/
├── src/                                  # React 19 + TypeScript + Vite (Dark Mode UI)
│   ├── App.tsx                           # Main state & Tauri IPC orchestration
│   ├── index.css                         # Dark mode styling
│   ├── types/photosorter.ts              # Shared TypeScript interfaces
│   └── components/
│       ├── FolderPanel.tsx               # Folder pickers, Copy/In-Place mode, progress & cancel
│       ├── RulesPanel.tsx                # Template editor, live preview, TOML/JSON rule config
│       ├── PreviewTable.tsx              # Dry-run table with filters, badges & collisions
│       ├── DuplicatesModal.tsx           # BLAKE3 duplicate group viewer
│       └── ActionBar.tsx                 # Export CSV, Duplicates, Undo, Apply
├── src-tauri/
│   ├── build.rs                          # Tauri build + Windows Common-Controls v6 manifest
│   ├── Cargo.toml                        # Rust dependencies (pure-Rust blake3, rayon, exif, etc.)
│   ├── tauri.conf.json                   # Window & bundle configuration
│   └── src/
│       ├── lib.rs                        # Tauri builder, command registration & E2E tests
│       ├── commands.rs                   # Async Tauri commands & scan-progress emitter
│       ├── config.rs                     # TOML/JSON RuleConfig loader & saver
│       ├── scanner.rs                    # Parallel directory walk, RAW+JPG+XMP pairing, duplicates
│       ├── metadata.rs                   # EXIF, imagesize, optional exiftool, blake3 hashing
│       ├── date_resolver.rs              # 4-tier date priority chain
│       ├── classifier.rs                 # Rule-based media classifier
│       ├── renamer.rs                    # Template renderer, collisions, Copy/In-Place, CSV
│       └── undo.rs                       # JSON undo log writer & rollback executor
└── tests/
    └── fixtures/                         # Sample test media (EXIF, RAW+JPG+XMP, duplicates, etc.)
```

---

## Quick Start & Build

### Prerequisites
- **Node.js** 20+ & **npm**
- **Rust** (`rustup`, stable toolchain)
- On Windows: WebView2 Runtime (pre-installed on Windows 10/11)

### Development
```bash
git clone https://github.com/Andreyy05/PhotoSorter.git
cd PhotoSorter
npm install
npm run tauri dev
```

### Production Build
```bash
npm run tauri build -- --no-bundle
```
The compiled Windows executable is created at `src-tauri/target/release/photosorter.exe` (alongside `WebView2Loader.dll` and `photosorter.exe.manifest`).

---

## Testing

Run the Rust unit & end-to-end fixture test suite (14 tests covering `config`, `metadata`, `scanner`, `date_resolver`, `classifier`, `renamer`, `undo`, and `tests/fixtures/`):

```bash
cd src-tauri
cargo test --lib
cargo clippy --all-targets -- -D warnings
```

Run the TypeScript + Vite production check:

```bash
npm run build
```