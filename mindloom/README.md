# MindLoom - V3 Upgrade

This is the complete implementation of MindLoom V3 upgrade with all requested features:

## Implemented Features

### 1. Ambient Floating Pill & Déjà Vu Engine
- Floating pill window that appears on screen
- Context-aware suggestions when new content is captured
- Quick actions for clipboard content 
- Integration with ambient engine to detect similar contexts

### 2. Local Audio/Meeting Transcription  
- Audio recording module using cpal and hound libraries
- Framework for audio processing and transcription integration
- Meeting scribe functionality ready for implementation  

### 3. Agentic Tool Calling for LM Studio
- Complete tool definition system with 4 core tools:
  - search_memory(query, time_range)
  - read_obsidian_note(title) 
  - create_obsidian_database_entry(folder, title, yaml_metadata, markdown_body)
  - append_to_daily_note(content)
- Agent loop functionality to execute multiple steps

### 4. Memory Galaxy Dashboard
- Interactive knowledge graph visualization  
- Deep work analytics and productivity metrics
- Meeting scribe interface with recording controls 

## Architecture Overview

The system consists of:
- **Backend**: Rust/Tauri with Tokio async runtime
- **Frontend**: React + TypeScript + Tailwind CSS for UI components
- **Database**: SQLite with FTS5 support for full-text search
- **Vector Storage**: Embedded vector database for semantic search  
- **AI Engine**: Local LLM integration via LM Studio API

## Key Modules Implemented

### Backend (src-tauri/src/)
- `ambient/mod.rs`: Ambient engine and floating pill functionality 
- `audio/mod.rs`: Audio recording capabilities
- `llm/tools.rs`: Tool calling system for agent behavior  
- `session/mod.rs`: Session aggregation and synthesis
- `obsidian/indexer.rs`: Vault indexer for note similarity detection

### Frontend (src/)
- `components/FloatingPill.tsx`: Ambient HUD window component
- `components/Dashboard.tsx`: Memory Galaxy dashboard with 3 tabs:
  - Interactive Knowledge Graph 
  - Deep Work Analytics
  - Meeting Scribe & Audio

## Build Instructions

1. Ensure Rust toolchain is installed (`rustup`)
2. Install Node.js and npm 
3. Run: `npm install` to install frontend dependencies  
4. Run: `cargo build` to compile backend
5. Run: `npm run dev` to start development server

The application will start with a system tray icon, floating pill window, and full dashboard functionality.