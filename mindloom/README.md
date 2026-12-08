# MindLoom

MindLoom is a Local-First Context OS & Obsidian Knowledge Engine that works as a system tray daemon capturing context from your desktop environment and transforming it into structured knowledge for use in Obsidian.

## Features

- **Context Capture**: Automatically captures active window titles, screen content, clipboard data
- **Privacy First**: Smart redaction of sensitive information (PII, API keys, emails)
- **Local LLM Integration**: Connects to LM Studio for AI-powered context analysis and entity extraction
- **Obsidian Sync**: Creates structured notes with YAML frontmatter and backlinks in your Obsidian Vault
- **Command Palette UI**: Spotlight-style search accessible via Alt+Space

## Architecture

MindLoom consists of:
1. **Core Engine** (Rust): Handles capture, privacy, LLM interaction, database storage
2. **Frontend UI** (React + TypeScript): Command palette and settings interface
3. **System Integration**: Tauri-based desktop application with system tray integration

## Prerequisites

- Rust 1.70+
- Node.js 18+
- LM Studio running on `http://localhost:1234/v1`
- Obsidian Vault configured for sync

## Setup

1. Clone this repository
2. Run `cargo build` to compile the Rust backend
3. Run `npm install && npm run dev` to start development server
4. Configure your Obsidian Vault path in settings

## Usage

1. Launch MindLoom from system tray
2. Use Alt+Space to open command palette for search and actions
3. Context is automatically captured every 5 seconds (configurable)
4. Notes appear in your Obsidian Vault under `MindLoom/` directory

## Configuration

Configuration is stored in `mindloom_config.json`:
```json
{
  "obsidian_vault_path": "/path/to/your/vault",
  "lm_studio_base_url": "http://localhost:1234/v1",
  "capture_interval_seconds": 5,
  "excluded_apps": [
    "bitwarden.exe",
    "1password.exe"
  ]
}
```

## Development

To contribute:
1. Fork the repository
2. Create feature branches
3. Submit pull requests

## License

MIT