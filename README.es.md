# ARA 1651 — Laboratorio de Polímeros y Plásticos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1651 logo">

> Lee el código de resina y separa con confianza.

## Qué hace

Laboratorio de Polímeros y Plásticos es un agente Rust local y privado (resin code triangles, acento #f472b6), con interfaz completa EN/PT/ES (inglés por defecto, preferencia guardada), API JSON y CLI. Cero dependencias, solo biblioteca estándar, sin red externa, sin telemetría.

## Demostración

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

![Captura](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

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

## Pruebas

```bash
make test    # core logic + trilingual (EN/PT/ES keys, selector, README links)
make check   # tests + deterministic chart diff + demo + example
```

## Privacidad

Todo funciona en tu máquina en 127.0.0.1:16510. Ningún dato sale del dispositivo; la demostración usa datos ficticios fijos y funciona totalmente sin conexión.

## Límites honestos

La aceptación para reciclaje varía por ciudad e instalación; el código identifica la resina, no garantiza reciclabilidad. Revisa las reglas locales.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
