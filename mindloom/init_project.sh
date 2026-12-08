#!/bin/bash

# Initialize MindLoom project structure and dependencies

echo "Initializing MindLoom project..."

# Create directory structure
mkdir -p src-tauri/src/{config,db,privacy,capture,llm,obsidian,ocr}
mkdir -p src/assets/icons
mkdir -p src-tauri/src/tests

# Create basic file structures using echo to avoid any issues with text encoding

echo "// Project initialization script" > README.md
cat >> README.md << EOF
# MindLoom

Local-First Context OS & Obsidian Knowledge Engine.

## Getting Started

1. Run \`cargo build\` to compile the backend
2. Run \`npm install && npm run dev\` for frontend development
3. Configure your settings in mindloom_config.json

EOF

echo "Project initialization complete!"
echo ""
echo "Next steps:"
echo "1. Create a config file with your Obsidian Vault path"
echo "2. Start LM Studio on http://localhost:1234/v1"
echo "3. Run 'cargo build' to compile the Rust backend"
echo "4. Run 'npm install && npm run dev' for frontend development"

# Create initial config
cat > mindloom_config.json << EOF
{
  "obsidian_vault_path": "/path/to/your/obsidian/vault",
  "lm_studio_base_url": "http://localhost:1234/v1",
  "capture_interval_seconds": 5,
  "excluded_apps": [
    "bitwarden.exe",
    "1password.exe"
  ]
}
EOF

echo ""
echo "Created initial configuration file (mindloom_config.json)"