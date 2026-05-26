output "ollama_endpoint" {
  value       = "http://localhost:11434"
  description = "Ollama API endpoint"
}

output "ollama_container" {
  value       = docker_container.ollama.name
  description = "Ollama container name"
}
