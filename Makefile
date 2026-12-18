.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1803 demo
serve: build
	./bin/ara1803 serve
grafico: build
	./bin/ara1803 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1803 grafico /tmp/ara1803-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1803-grafico-check.svg
	./bin/ara1803 demo > /dev/null
	./bin/ara1803 journey exemplo/viagem.json > /dev/null
clean:
	cargo clean
