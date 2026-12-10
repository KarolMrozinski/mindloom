# MindLoom - V3.5 Upgrade

This is the complete implementation of MindLoom V3.5 upgrade with browser companion extension and local ingest API.

## Implemented Features

### 1. Local Ingest Bridge (`src-tauri/src/bridge/mod.rs`)
- Lightweight HTTP server on `127.0.0.1:47291` for secure content ingestion
- POST endpoint `/api/v1/ingest` that accepts web page content from browser extension  
- Authentication with Bearer token verification (secure local-only interface)
- Privacy processing through existing privacy engine 
- Database storage and vector indexing of ingested content
- Direct integration with Obsidian note creation when requested

### 2. Browser Companion Extension (`browser-extension/`)
- Complete Manifest V3 extension for Chrome, Brave, Edge, Arc browsers
- Context menu items:  
  - "Weave Page to Obsidian (MindLoom)" 
  - "Save Selection to MindLoom"
- Content script that extracts clean article content from web pages
- Popup interface for configuring bridge port and API token
- Background service worker with proper error handling

## Architecture Overview

The system consists of:
- **Backend**: Rust/Tauri with Tokio async runtime  
- **Frontend**: React + TypeScript + Tailwind CSS for UI components
- **Database**: SQLite with FTS5 support for full-text search
- **Vector Storage**: Embedded vector database for semantic search  
- **AI Engine**: Local LLM integration via LM Studio API

## Key Modules Implemented

### Backend (src-tauri/src/)
- `bridge/mod.rs`: Secure local ingest HTTP server 
- All existing modules remain unchanged (capture, privacy, db, llm, obsidian, session, rag, ambient, audio)

### Frontend (src/)  
- Existing components remain as-is
- Dashboard and Floating Pill functionality preserved

### Browser Extension (browser-extension/)
- Complete extension with manifest.json, background.js, content.js, popup.html, popup.js
- Context menu integration
- Clean content extraction from web pages  

## Build Instructions

1. Ensure Rust toolchain is installed (`rustup`)
2. Install Node.js and npm 
3. Run: `npm install` to install frontend dependencies  
4. Run: `cargo build` to compile backend
5. Run: `npm run dev` to start development server

The application will start with:
- System tray icon for MindLoom daemon
- Floating pill window for ambient context awareness  
- Browser extension installed and ready to use
- Memory Galaxy dashboard available via command palette (Alt+Space)

## Extension Usage

1. Install the browser extension in your preferred browser
2. Configure settings through the extension popup if needed (default port 47291, token "mindloom-api-token-12345")
3. Navigate to any web page or select text  
4. Right-click and use context menu options:
   - "Weave Page to Obsidian" - Extracts article content and creates an Obsidian note
   - "Save Selection to MindLoom" - Saves selected text to your knowledge base

## Security Features

- Bridge server only listens on localhost (`127.0.0.1`)
- API token authentication required for all ingest requests  
- All content processed through privacy engine before storage
- No external network dependencies during ingestion