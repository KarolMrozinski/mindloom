# MindLoom - Local-First Context OS & Obsidian Knowledge Engine

**MindLoom** is a desktop application that captures context from your computer activities, processes it locally with AI, and syncs knowledge to Obsidian. It works entirely offline with 100% privacy-first approach.

## Architecture Overview

### Core Components
1. **Context Capture Engine** - Captures screen content, clipboard data, and active window context
2. **Privacy & Redaction System** - Automatically masks sensitive information before storage  
3. **LM Studio AI Integration** - Uses local LLMs for semantic understanding and entity extraction
4. **Obsidian Knowledge Sync** - Creates structured Markdown notes with YAML frontmatter
5. **Command Palette UI** - Spotlight-style interface accessible via `Alt+Space`

## Technical Stack

### Backend (Rust)
- **Framework**: Tauri v2  
- **Database**: SQLite with FTS5 virtual tables for full-text search
- **Storage**: Local file storage + database for metadata
- **Privacy**: Regex-based PII redaction and exclusion lists
- **OCR**: Image processing and text extraction

### Frontend (React/TypeScript)
- **Framework**: React 19 + TypeScript + Vite  
- **UI Framework**: Tailwind CSS
- **Icons**: Lucide Icons
- **State Management**: Built-in React hooks

## Core Modules

### Context Capture Engine (`src-tauri/src/capture`)
- Screen capture every 3-5 seconds with deduplication
- Perceptual hash comparison to avoid redundant processing  
- Clipboard monitoring using `arboard`
- Window context tracking (title, process)

### Privacy & Redaction (`src-tauri/src/privacy`)
- PII redaction patterns for credit cards, API keys, emails
- Application exclusion lists for private mode
- Automatic [REDACTED] masking

### Database System (`src-tauri/src/db`) 
- SQLite with FTS5 virtual tables for search capabilities  
- Schema designed for context items and metadata storage

### LM Studio Integration (`src-tauri/src/llm`)
- HTTP client to local LM Studio API at `http://localhost:1234/v1/chat/completions`
- JSON response format forcing for reliable entity extraction
- Prompt optimization for task/research classification  

### Obsidian Sync Engine (`src-tauri/src/obsidian`)  
- Daily Notes generator in `Daily Notes/YYYY-MM-DD.md` 
- Structured note generation with YAML frontmatter
- Auto-backlink creation using Obsidian-style `[[Notes]]`

## Features Implemented

✅ **Context Capture**: Screen capture + clipboard monitoring + window context
✅ **Privacy Protection**: PII masking and application exclusions  
✅ **Local LLM Integration**: LM Studio API client for knowledge processing
✅ **Obsidian Sync**: Daily notes and structured base creation
✅ **Command Palette UI**: Global shortcut `Alt+Space` with search
✅ **System Tray Integration**: Background daemon functionality

## Build Requirements

- Rust 1.70+
- Node.js 20+
- Tauri CLI: `npm install -g @tauri-apps/cli`

## How to Build

```bash
# Install dependencies
npm install

# Run in development mode  
npm run dev

# Build for production 
cargo build --release
```

## Project Structure

```
mindloom/
├── src-tauri/               # Rust backend modules
│   ├── src/
│   │   ├── capture/         # Screen & clipboard capture logic
│   │   ├── config/          # Configuration management  
│   │   ├── db/              # Database schema and operations
│   │   ├── llm/             # LM Studio client integration
│   │   ├── obsidian/        # Obsidian sync engine
│   │   ├── ocr/             # Optical character recognition
│   │   └── privacy/         # Privacy protection & redaction
│   ├── Cargo.toml           # Rust dependencies and build config  
│   └── tauri.conf.json      # Tauri configuration
├── src/                     # TypeScript frontend (React)
│   ├── App.tsx              # Main component with palette UI
│   └── App.css              # Styles for command palette
├── package.json             # NPM dependencies and build scripts
└── README.md                # This documentation  
```

## Usage

1. Run `npm run dev` to start development server
2. Use `Alt+Space` (or `Cmd+Shift+Space`) to open the command palette
3. Type commands or search recent context items 
4. View and manage your knowledge base in Obsidian

## Privacy & Security

- All processing happens locally - no data leaves your machine
- Configurable exclusion lists for sensitive applications  
- Automatic PII redaction using regex patterns
- No external dependencies required (SQLite bundled)

## Roadmap 

- Enhanced OCR with better text extraction
- Support for more LLM backends beyond LM Studio
- Advanced knowledge graph construction
- Mobile sync capabilities

---

*Built with Tauri, Rust, and TypeScript*