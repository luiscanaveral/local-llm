terraform {
  required_providers {
    docker = {
      source  = "kreuzwerker/docker"
      version = "~> 3.0"
    }
  }
}

provider "docker" {
  host = "unix:///var/run/docker.sock"
}

resource "docker_image" "ollama" {
  name         = "ollama/ollama:latest"
  keep_locally = true
}

resource "docker_container" "ollama" {
  name    = "ollama-server"
  image   = docker_image.ollama.image_id
  restart = "always"

  ports {
    internal = 11434
    external = 11434
  }

  volumes {
    host_path      = abspath("${path.module}/ollama_data")
    container_path = "/root/.ollama"
  }

  command = ["serve"]
}

resource "null_resource" "pull_model" {
  depends_on = [docker_container.ollama]

  provisioner "local-exec" {
    command = <<EOT
      sleep 5
      curl -s http://localhost:11434/api/pull -d '{"name": "llama3.2:1b"}'
    EOT
  }
}
