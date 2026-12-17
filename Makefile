.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1219 demo
serve: build
	./bin/ara1219 serve
grafico: build
	./bin/ara1219 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1219 grafico /tmp/ara1219-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1219-grafico-check.svg
	./bin/ara1219 demo > /dev/null
	./bin/ara1219 simulate exemplo/cenarios.json > /dev/null
clean:
	cargo clean
