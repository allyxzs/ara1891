.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1891 demo
serve: build
	./bin/ara1891 serve
grafico: build
	./bin/ara1891 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1891 grafico /tmp/ara1891-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1891-grafico-check.svg
	./bin/ara1891 demo > /dev/null
	./bin/ara1891 plan exemplo/matches.json > /dev/null
clean:
	cargo clean
