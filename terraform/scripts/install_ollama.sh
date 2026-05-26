#!/usr/bin/env bash
set -euxo pipefail

# Install Ollama on Linux (Ubuntu/Debian)
curl -fsSL https://ollama.com/install.sh | sh

# Wait for service to start
sleep 3

# Pull a model
ollama pull llama3.2:1b

echo "Ollama installed and running on port 11434"
