.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1695 demo
serve: build
	./bin/ara1695 serve
grafico: build
	./bin/ara1695 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1695 grafico assets/.grafico-check.svg
	diff assets/grafico.svg assets/.grafico-check.svg
	rm -f assets/.grafico-check.svg
	./bin/ara1695 demo > /dev/null
	./bin/ara1695 explore exemplo/institutes.json > /dev/null
clean:
	cargo clean
