<div align="center">

  # 🧵 MindLoom

  ### *Privacy-Native Context OS & Obsidian Knowledge Engine*

  [![Tauri v2](https://img.shields.io/badge/Tauri-v2.0-blue?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app/)
  [![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
  [![React 19](https://img.shields.io/badge/React-19.0-61DAFB?style=for-the-badge&logo=react&logoColor=white)](https://react.dev/)
  [![Obsidian](https://img.shields.io/badge/Obsidian-Vault%20Sync-7057FF?style=for-the-badge&logo=obsidian&logoColor=white)](https://obsidian.md/)
  [![LM Studio](https://img.shields.io/badge/LM%20Studio-Local%20LLM-purple?style=for-the-badge)](https://lmstudio.ai/)
  [![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)](LICENSE)

  <p align="center">
    <b>A privacy-native operating system that continuously transforms unstructured desktop activity into structured, actionable organizational knowledge—enabling fully automated workflow synthesis with zero cloud footprint.</b>
  </p>

  <p align="center">
    <a href="#-key-features">Key Features</a> •
    <a href="#-architecture">Architecture</a> •
    <a href="#-getting-started">Getting Started</a> •
    <a href="#-tech-stack">Tech Stack</a> •
    <a href="#-privacy--security">Privacy</a>
  </p>

</div>

---

## 💡 What is MindLoom?

**MindLoom** runs as a lightweight, zero-latency system tray daemon acting as a photographic memory for knowledge workers, software engineers, and researchers.

By combining continuous sub-second screen capture, local OCR, automated PII scrubbing, embedded vector search, and direct orchestration with **LM Studio**, MindLoom synthesizes your raw daily digital footprint into structured Markdown, automated daily logs, and dynamic YAML frontmatter straight into your **Obsidian Vault**.

---

## 🔥 Key Features

- **🛡️ 100% Local & Privacy-First:** Zero cloud dependencies. Your screen history, OCR text, and embeddings never leave your local machine.
- **⚡ Sub-Second Deduplicated Capture:** Intelligently monitors active applications and screen changes using perceptual hashing to conserve CPU/RAM.
- **🕵️ Smart Local PII Redaction:** Automated regex-based scrubbing of credit cards, API keys (`sk-...`, `ghp_...`), passwords, and national IDs before storage.
- **🧠 Local LLM Knowledge Extraction:** Connects to LM Studio (`localhost:1234`) to classify activity into structured entities (*Research, Code, Tasks, Contacts*).
- **🕸️ Obsidian Auto-Weaving:** Automatically generates `Daily Notes/YYYY-MM-DD.md`, inserts `- [ ]` tasks, updates dynamic YAML frontmatter, and auto-links matching `[[WikiLinks]]`.
- **🔍 Hybrid Vector & FTS5 Search:** Embedded `fastembed` vector search combined with SQLite FTS5 for lightning-fast Spotlight-style retrieval (`Alt + Space`).

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                                MINDLOOM CORE ENGINE                             │
└─────────────────────────────────────────────────────────────────────────────────┘
         │                                                        │
 ┌───────┴────────┐                                      ┌────────┴───────┐
 │ OS Interactions│                                      │ UI Layer       │
 └───────┬────────┘                                      └────────┬───────┘
         ├─► Clipboard Watcher (arboard)                          │
         ├─► Screen Capture & Frame Diff (xcap)                   ├─► React 19 + Vite
         └─► Local OCR Engine (ocrs)                              ├─► Command Palette (Alt+Space)
                 │                                                └─► System Tray Control
                 ▼
 ┌────────────────────────────────┐
 │ Privacy Filter & PII Redaction │ ──► Regex Scrubber ([REDACTED])
 └────────────────────────────────┘
                 │
                 ▼
 ┌────────────────────────────────┐
 │ Storage & Vector Indexing      │ ──► SQLite (FTS5) + FastEmbed (ONNX)
 └────────────────────────────────┘
                 │
                 ▼
 ┌────────────────────────────────┐
 │ Local LLM Orchestration        │ ──► LM Studio Engine (JSON Structured Output)
 └────────────────────────────────┘
                 │
                 ▼
 ┌────────────────────────────────┐
 │ Obsidian Vault Synchronization │ ──► Daily Notes & Knowledge Graphs ([[WikiLinks]])
 └────────────────────────────────┘
```

---

## 🛠️ Tech Stack

| Domain | Technology | Description |
| :--- | :--- | :--- |
| **Desktop Framework** | `Tauri v2` | Ultra-lightweight native desktop runtime |
| **Core Daemon** | `Rust` + `Tokio` | Async execution engine with sub-100MB RAM usage |
| **Frontend UI** | `React 19` + `TypeScript` + `Tailwind` | Modern Spotlight UI with Lucide icons |
| **Relational & Search DB** | `SQLite` (`rusqlite bundled`) | FTS5 full-text indexing & metadata store |
| **Vector Engine** | `fastembed` + ONNX | Embedded cosine-similarity vector search |
| **Local LLM Client** | `reqwest` | OpenAI-compatible HTTP client for LM Studio |

---

## 🚀 Getting Started

### Prerequisites

- **Rust** (latest stable toolchain)
- **Node.js** (v18+ or `pnpm` / `yarn`)
- **LM Studio** running locally with an active model (e.g., `Qwen-Coder` or `Llama-3`) serving on `http://localhost:1234`

### Installation & Run

1. **Clone the repository:**
   ```bash
   git clone https://github.com/KarolMrozinski/mindloom.git
   cd mindloom
   ```

2. **Install frontend dependencies:**
   ```bash
   npm install
   ```

3. **Launch in development mode:**
   ```bash
   npm run tauri dev
   ```

4. **Build for Production:**
   ```bash
   npm run tauri build
   ```

---

## 🔒 Privacy & Security Architecture

<details>
<summary><b>Click to expand Privacy Specs</b></summary>

<br />

MindLoom is designed around **Zero-Trust Local Execution**:

1. **Application Blacklisting:** Configurable process blacklist (e.g., Bitwarden, 1Password, banking apps, private browsing windows) automatically pauses recording.
2. **Deterministic Masking:** Regex-based sanitization runs synchronously in memory *before* data reaches SQLite or vector databases.
3. **Air-Gapped Operation:** No analytics, no phone-home telemetry, no third-party APIs. Your knowledge graph stays exclusively on your machine.
</details>

---

<div align="center">

  <sub>Crafted for high-assurance local intelligence. Standardized under MIT License.</sub>

</div>