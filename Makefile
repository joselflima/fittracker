.DEFAULT_GOAL := help
.PHONY: help up down logs ps test lint build check user browser
help:
	@echo "make check    Executar lint, testes, build e testes de API"
	@echo "make browser  Verificar a interface com Playwright"
	@echo "make up       Construir e iniciar a aplicação no Docker"
	@echo "make user     Criar uma conta no contêiner local"
up:
	docker compose up --build -d
down:
	docker compose down
ps:
	docker compose ps
logs:
	docker compose logs -f web
test:
	cargo test --locked
lint:
	cargo fmt --all --check
	cargo clippy --locked --all-targets -- -D warnings
build:
	cargo build --locked
	pnpm --dir frontend build
check: lint test build
	./script/check-app
browser: build
	./script/check-app --browser
user:
	docker compose exec web /usr/app/fittracker-cli --environment production task create_user
