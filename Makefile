.PHONY: build run check clippy test clean fmt doc install release help docker-build docker-run docker-clean

# Default target
all: check clippy build

# Development targets
build:
	cargo build

run:
	cargo run

check:
	cargo check

clippy:
	cargo clippy -- -W clippy::pedantic -D warnings

clippy-fix:
	cargo clippy --fix --allow-dirty -- -W clippy::pedantic

fmt:
	cargo fmt

fmt-check:
	cargo fmt -- --check

test:
	cargo test

doc:
	cargo doc --open

# Release targets
release:
	cargo build --release

install:
	cargo install --path .

# Docker targets
docker-build:
	docker build -t ivanhoe .

docker-run:
	docker run --rm -it \
		-e DISPLAY=$$DISPLAY \
		-v /tmp/.X11-unix:/tmp/.X11-unix \
		-v ~/.aws:/root/.aws:ro \
		ivanhoe

docker-clean:
	docker rmi ivanhoe || true

# Maintenance targets
clean:
	cargo clean

update:
	cargo update

audit:
	cargo audit

# Quality assurance
qa: fmt-check check clippy test

# Help target
help:
	@echo "Available targets:"
	@echo "  build        - Build the project"
	@echo "  run          - Run the application"
	@echo "  check        - Check code without building"
	@echo "  clippy       - Run clippy linter with pedantic warnings"
	@echo "  clippy-fix   - Auto-fix clippy issues"
	@echo "  fmt          - Format code"
	@echo "  fmt-check    - Check code formatting"
	@echo "  test         - Run tests"
	@echo "  doc          - Generate and open documentation"
	@echo "  release      - Build optimized release version"
	@echo "  install      - Install binary to cargo bin"
	@echo "  docker-build - Build Docker image"
	@echo "  docker-run   - Run application in Docker container"
	@echo "  docker-clean - Remove Docker image"
	@echo "  clean        - Clean build artifacts"
	@echo "  update       - Update dependencies"
	@echo "  audit        - Security audit of dependencies"
	@echo "  qa           - Run all quality assurance checks"
	@echo "  all          - Run check, clippy, and build"
