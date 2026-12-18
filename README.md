# ARA 1651 — Polymers and Plastics Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1651 logo">

> Read the resin code, sort with confidence.

## What it does

Polymers and Plastics Lab is a local-first Rust agent for polymer types and recycling codes. It serves a dark premium dashboard (resin code triangles, accent #f472b6) with a complete EN/PT/ES interface (English by default, preference saved), a JSON API and a CLI. Zero dependencies, standard library only, no external network, no telemetry.

## Demo

```bash
./bin/ara1651 demo
./bin/ara1651 classify exemplo/polimero.json
```

Input (`exemplo/polimero.json`):

```json
{
  "code": 5,
  "contaminated": 0
}
```

Output:

```json
{"code":5,"resin":"PP","full_name":"Polypropylene","recyclability_score":8,"effective_score":8,"contaminated":false,"typical_uses":"containers, caps","verdict":"widely accepted where collected"}
```

![Screenshot](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

```bash
./bin/ara1651 serve        # http://127.0.0.1:16510
./bin/ara1651 --version
./bin/ara1651 grafico assets/grafico.svg
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1651","porta":16510}`
- `GET /api/demo` → deterministic offline demo result
- `POST /api/classify` → JSON body like `exemplo/polimero.json`, returns the analysis

## Tests

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacy

Everything runs on your machine at 127.0.0.1:16510. No data leaves the device; the demo uses fixed fictional data and works fully offline.

## Honest limits

Recycling acceptance varies by city and facility; the code identifies resin, not guaranteed recyclability. Check local rules.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
