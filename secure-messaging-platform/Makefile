.PHONY: all build test clean fmt clippy audit

all: build

build:
	cargo build --release

test:
	cargo test --all

clean:
	cargo clean

fmt:
	cargo fmt --all -- --check

clippy:
	cargo clippy --all-targets --all-features -- -D warnings

audit:
	cargo audit

run-server:
	cd server && cargo run

run-client:
	cd client && cargo run

docker-build:
	docker build -f build/Dockerfile -t secure-messaging-server .
	docker build -f build/Dockerfile.client -t secure-messaging-client .