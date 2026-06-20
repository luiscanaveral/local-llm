use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
struct AppState {
    client: reqwest::Client,
    ollama_url: String,
}

#[derive(Deserialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: Option<bool>,
}

#[derive(Serialize)]
struct GenerateResponse {
    response: String,
    model: String,
    metadata: ResponseMetadata,
}

#[derive(Serialize)]
struct ResponseMetadata {
    duration_ms: u64,
    prompt_tokens: u32,
    completion_tokens: u32,
}

#[derive(Deserialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: Option<bool>,
}

#[derive(Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatResponse {
    message: ChatMessage,
    model: String,
    metadata: ResponseMetadata,
}

#[derive(Deserialize)]
struct OllamaGenerateResponse {
    response: String,
    done: bool,
    prompt_eval_count: Option<u32>,
    eval_count: Option<u32>,
    eval_duration: Option<u64>,
    total_duration: Option<u64>,
}

#[derive(Deserialize)]
struct OllamaChatResponse {
    message: OllamaChatMessage,
    done: bool,
    prompt_eval_count: Option<u32>,
    eval_count: Option<u32>,
    eval_duration: Option<u64>,
    total_duration: Option<u64>,
}

#[derive(Deserialize)]
struct OllamaChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ListModelsResponse {
    models: Vec<ModelInfo>,
}

#[derive(Serialize, Deserialize)]
struct ModelInfo {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<String>,
}

#[derive(Deserialize)]
struct OllamaListResponse {
    models: Vec<OllamaModelEntry>,
}

#[derive(Deserialize)]
struct OllamaModelEntry {
    name: String,
    size: Option<i64>,
}

async fn health() -> &'static str {
    "OK"
}

async fn list_models(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ListModelsResponse>, StatusCode> {
    let resp = state
        .client
        .get(format!("{}/api/tags", state.ollama_url))
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let ollama_resp: OllamaListResponse = resp
        .json()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let models: Vec<ModelInfo> = ollama_resp
        .models
        .into_iter()
        .map(|m| ModelInfo {
            name: m.name,
            size: m.size.map(|s| format!("{:.2} GB", s as f64 / 1e9)),
        })
        .collect();

    Ok(Json(ListModelsResponse { models }))
}

async fn generate(
    State(state): State<Arc<AppState>>,
    Json(req): Json<GenerateRequest>,
) -> Result<Json<GenerateResponse>, StatusCode> {
    let start = Instant::now();

    let body = serde_json::json!({
        "model": req.model,
        "prompt": req.prompt,
        "stream": req.stream.unwrap_or(false),
    });

    let resp = state
        .client
        .post(format!("{}/api/generate", state.ollama_url))
        .json(&body)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let ollama_resp: OllamaGenerateResponse = resp
        .json()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let duration_ms = start.elapsed().as_millis() as u64;

    Ok(Json(GenerateResponse {
        response: ollama_resp.response,
        model: req.model,
        metadata: ResponseMetadata {
            duration_ms,
            prompt_tokens: ollama_resp.prompt_eval_count.unwrap_or(0),
            completion_tokens: ollama_resp.eval_count.unwrap_or(0),
        },
    }))
}

async fn chat(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, StatusCode> {
    let start = Instant::now();

    let body = serde_json::json!({
        "model": req.model,
        "messages": req.messages,
        "stream": req.stream.unwrap_or(false),
    });

    let resp = state
        .client
        .post(format!("{}/api/chat", state.ollama_url))
        .json(&body)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let ollama_resp: OllamaChatResponse = resp
        .json()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let duration_ms = start.elapsed().as_millis() as u64;

    Ok(Json(ChatResponse {
        message: ChatMessage {
            role: ollama_resp.message.role,
            content: ollama_resp.message.content,
        },
        model: req.model,
        metadata: ResponseMetadata {
            duration_ms,
            prompt_tokens: ollama_resp.prompt_eval_count.unwrap_or(0),
            completion_tokens: ollama_resp.eval_count.unwrap_or(0),
        },
    }))
}

async fn pull_model(
    State(state): State<Arc<AppState>>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let resp = state
        .client
        .post(format!("{}/api/pull", state.ollama_url))
        .json(&req)
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    let body: serde_json::Value = resp.json().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(body))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let ollama_url = std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".into());
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:38080".into());

    let state = Arc::new(AppState {
        client: reqwest::Client::new(),
        ollama_url: ollama_url.clone(),
    });

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/tags", get(list_models))
        .route("/api/generate", post(generate))
        .route("/api/chat", post(chat))
        .route("/api/pull", post(pull_model))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    tracing::info!("Listening on {bind_addr} (Ollama backend: {ollama_url})");
    axum::serve(listener, app).await.unwrap();
}
