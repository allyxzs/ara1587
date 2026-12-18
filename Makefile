.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1587 demo
grafico:
	./bin/ara1587 grafico assets/grafico.svg
serve:
	./bin/ara1587 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1587 grafico /tmp/ara1587-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1587-grafico-check.svg
	./bin/ara1587 demo > /dev/null
	./bin/ara1587 explain exemplo/courses.json > /dev/null
clean:
	rm -rf target __pycache__ node_modules dist bin/.ara1587-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
