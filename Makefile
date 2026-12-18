.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1651 demo
grafico:
	./bin/ara1651 grafico assets/grafico.svg
serve:
	./bin/ara1651 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1651 grafico .check-grafico.svg
	diff assets/grafico.svg .check-grafico.svg
	rm -f .check-grafico.svg
	./bin/ara1651 demo > /dev/null
	./bin/ara1651 classify exemplo/polimero.json > /dev/null
clean:
	rm -rf target __pycache__ node_modules bin/.ara1651-bin .check-grafico.svg
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
