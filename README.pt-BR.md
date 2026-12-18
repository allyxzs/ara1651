# ARA 1651 — Laboratório de Polímeros e Plásticos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1651 logo">

> Leia o código da resina e separe com confiança.

## O que faz

Laboratório de Polímeros e Plásticos é um agente Rust local e privado (resin code triangles, acento #f472b6), com interface completa EN/PT/ES (inglês padrão, preferência salva), API JSON e CLI. Zero dependências, só biblioteca padrão, sem rede externa, sem telemetria.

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

![Print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacidade

Tudo roda na sua máquina em 127.0.0.1:16510. Nenhum dado sai do dispositivo; a demo usa dados fictícios fixos e funciona totalmente offline.

## Limites honestos

A aceitação para reciclagem varia por cidade e instalação; o código identifica a resina, não garante reciclabilidade. Confira as regras locais.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
