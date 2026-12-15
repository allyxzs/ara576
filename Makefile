# ARA 576 — Rádio & TV
.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara576 demo
serve: build
	./bin/ara576 serve
grafico: build
	./bin/ara576 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara576 grafico /tmp/grafico-576.svg
	diff assets/grafico.svg /tmp/grafico-576.svg
	./bin/ara576 analisar exemplo/grade.json > /dev/null
clean:
	cargo clean
