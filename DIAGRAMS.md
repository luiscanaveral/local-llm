# Flow Diagrams

## Provisioning Flow

How the infrastructure is set up from scratch.

```mermaid
sequenceDiagram
    actor User
    participant Task as Taskfile
    participant TF as Terraform
    participant Docker as Docker Daemon
    participant OllamaC as Ollama Container
    participant Model as LLM Model

    User->>Task: task terraform-apply
    Task->>TF: terraform init + apply

    TF->>Docker: docker pull ollama/ollama
    Docker-->>TF: image ready

    TF->>Docker: docker run ollama/ollama
    Docker->>OllamaC: start container (port 11434)
    OllamaC-->>Docker: serving

    TF->>OllamaC: POST /api/pull (llama3.2:1b)
    OllamaC->>Model: download weights
    Model-->>OllamaC: model ready
    OllamaC-->>TF: pull complete

    TF-->>Task: infrastructure ready
    Task-->>User: Ollama running on :11434
```

## Rust API Startup Flow

How the Rust API connects to Ollama.

```mermaid
sequenceDiagram
    actor User
    participant Task as Taskfile
    participant Cargo as Cargo
    participant API as Rust API (axum)
    participant Ollama as Ollama (port 11434)

    User->>Task: task run-api
    Task->>Cargo: cargo run

    Cargo->>API: compile & start
    API->>API: bind 0.0.0.0:38080
    API->>API: register routes:<br/>/health, /api/tags,<br/>/api/generate, /api/chat, /api/pull

    API-->>Cargo: listening
    Cargo-->>Task: ready
    Task-->>User: Rust API on :38080
```

## Chat Request Flow

How a user message travels through the system.

```mermaid
sequenceDiagram
    actor User
    participant Task as Taskfile
    participant API as Rust API (:38080)
    participant Ollama as Ollama (:11434)
    participant LLM as llama3.2:1b

    User->>Task: task api-chat
    Task->>API: POST /api/chat<br/>{"model":"llama3.2:1b", "messages":[...]}

    API->>API: parse request
    API->>Ollama: POST /api/chat<br/>(forwarded JSON)

    Ollama->>LLM: inference
    LLM-->>Ollama: generated response
    Ollama-->>API: {"message":{"role":"assistant","content":"..."}}

    API->>API: transform response
    API-->>Task: {"message":..., "model":"llama3.2:1b"}
    Task-->>User: pretty-printed JSON
```

## Direct Ollama Access Flow

Bypassing the Rust API for debugging.

```mermaid
sequenceDiagram
    actor User
    participant Task as Taskfile
    participant Ollama as Ollama (:11434)
    participant LLM as llama3.2:1b

    User->>Task: task chat-direct
    Task->>Ollama: POST /api/chat<br/>{"model":"llama3.2:1b", "messages":[...]}

    Ollama->>LLM: inference
    LLM-->>Ollama: generated response
    Ollama-->>Task: {"message":{"role":"assistant","content":"..."}}

    Task-->>User: pretty-printed JSON
```

## Teardown Flow

How to clean up all resources.

```mermaid
sequenceDiagram
    actor User
    participant Task as Taskfile
    participant TF as Terraform
    participant Docker as Docker Daemon
    participant OllamaC as Ollama Container

    User->>Task: task terraform-destroy
    Task->>TF: terraform destroy

    TF->>Docker: docker stop ollama-server
    Docker->>OllamaC: SIGTERM
    OllamaC-->>Docker: stopped

    TF->>Docker: docker rm ollama-server
    Docker-->>TF: removed

    TF-->>Task: infrastructure destroyed
    Task-->>User: clean
```
