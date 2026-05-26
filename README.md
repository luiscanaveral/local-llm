# Local LLM Server with Ollama + Rust API

Provision a local Ollama LLM server via Terraform (Docker) and interact through a Rust API proxy on port `38080`.

## Architecture

```
┌──────────┐     port 38080     ┌──────────────┐     port 11434     ┌──────────────┐
│  Client   │ ─────────────────►│  Rust API    │ ─────────────────►│  Ollama       │
│  (curl /  │                   │  (axum)      │                   │  (Docker)     │
│   Task)   │◄──────────────────│              │◄──────────────────│              │
└──────────┘                   └──────────────┘                   └──────────────┘
```

## Prerequisites

| Tool | Version | Why |
|---|---|---|
| [Docker](https://docs.docker.com/get-docker/) | latest | Runs the Ollama container |
| [Terraform](https://developer.hashicorp.com/terraform/downloads) | >= 1.6 | Provisions the container |
| [Rust](https://rustup.rs/) | >= 1.75 | Compiles the API server |
| [Task](https://taskfile.dev/installation/) | >= 3 | Runs the curated commands |
| [jq](https://jqlang.github.io/jq/) | latest | Pretty-prints JSON responses |

## Quick Start

```bash
# 1. Provision the Ollama container (Docker + pull default model)
task terraform-apply

# 2. Build the Rust API
task build-api

# 3. Run the Rust API (listens on 0.0.0.0:38080)
task run-api

# 4. In another terminal, try it out
task api-chat
```

## All Tasks

### Terraform

| Task | Description |
|---|---|
| `task terraform-init` | Initialize Terraform providers |
| `task terraform-plan` | Preview infrastructure changes |
| `task terraform-apply` | Create the Ollama Docker container |
| `task terraform-destroy` | Remove the container |
| `task terraform-fmt` | Format HCL files |

### Rust API

| Task | Description |
|---|---|
| `task build-api` | Release build |
| `task run-api` | Run in dev mode |
| `task check-api` | Type-check without producing a binary |
| `task fmt-api` | Format with `cargo fmt` |

### Direct Ollama Commands (port 11434)

| Task | Description |
|---|---|
| `task pull-model` | Pull `llama3.2:1b` |
| `task list-models` | List pulled models |
| `task generate-direct` | Generate text completion |
| `task chat-direct` | Send a chat message |
| `task delete-model` | Remove a model |

### Via Rust API (port 38080)

| Task | Description |
|---|---|
| `task api-health` | Health check |
| `task api-list-models` | List models |
| `task api-generate` | Generate completion |
| `task api-chat` | Chat |
| `task api-pull` | Pull a model |

### Lifecycle

| Task | Description |
|---|---|
| `task setup-all` | `terraform-apply` + `build-api` |
| `task docker-logs` | Tail the ollama container logs |

## Environment Variables

| Variable | Default | Description |
|---|---|---|
| `OLLAMA_URL` | `http://localhost:11434` | Ollama backend address |
| `BIND_ADDR` | `0.0.0.0:38080` | Rust API listen address |

## Project Structure

```
.
├── Taskfile.yml            # Curated commands (task)
├── terraform/
│   ├── main.tf             # Docker provider — Ollama container
│   ├── variables.tf        # Configurable model name
│   ├── outputs.tf          # Endpoint outputs
│   └── scripts/
│       └── install_ollama.sh   # Native Linux install (alternative)
├── api/
│   ├── Cargo.toml          # Rust dependencies
│   └── src/
│       └── main.rs         # Axum server proxying Ollama
└── DIAGRAMS.md             # Mermaid sequence diagrams
```

## Manual Native Install (without Docker)

If you prefer a bare-metal Linux VM instead of Docker:

```bash
chmod +x terraform/scripts/install_ollama.sh
./terraform/scripts/install_ollama.sh
```

Then modify your Terraform to use the `null` or `ssh` provider to target that VM instead of Docker.

## Troubleshooting

### `terraform: executable file not found in $PATH`

Terraform isn't installed. Install it with:

```bash
brew install terraform
```

### `cargo: executable file not found in $PATH`

Rust/Cargo isn't installed. Install it with:

```bash
brew install rust
```
