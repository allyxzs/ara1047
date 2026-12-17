.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1047 demo

grafico: build
	./bin/ara1047 grafico assets/grafico.svg

serve: build
	./bin/ara1047 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara1047 grafico /tmp/ara1047-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1047-grafico-check.svg
	./bin/ara1047 demo > /dev/null
	./bin/ara1047 map exemplo/filtro.json > /dev/null

clean:
	cargo clean
