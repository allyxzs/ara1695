# ARA 1695 · Cuaderno de la Ciencia Brasileña

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Mapea institutos, áreas y descubrimientos en Brasil — sin conexión.

## Qué hace

Cuaderno de institutos de investigación y descubrimientos brasileños — mapa verde de laboratorios, dark premium glass UI with its own palette (`#f87171`), built in Rust with the standard library only, zero dependencies. Abre la página local, cambia EN/PT/ES (la elección se guarda), busca/filtra las tarjetas, edita el JSON y ejecuta el análisis. Todo funciona sin conexión.

## Salida de la demo (sin conexión, datos fijos)

```json
{
  "average_score": 71.7,
  "categories": {
    "Central-West": 1,
    "North": 1,
    "Southeast": 4
  },
  "items": [
    {
      "category": "Southeast",
      "collaborations": 24,
      "detail": "Public health · 55 discoveries · 24 collaborations",
      "discoveries": 55,
      "field": "Public health",
      "name": "Fiocruz",
      "score": 99
    },
    {
      "category": "Central-West",
      "collaborations": 20,
      "detail": "Agriculture · 48 discoveries · 20 collaborations",
      "discoveries": 48,
      "field": "Agriculture",
      "name": "Embrapa",
      "score": 85
    }
  ],
  "note": "Impact index = min(100, discoveries*1.1 + collaborations*1.6); notebook aid, not an official ranking.",
  "regions_covered": 3,
  "top": "Fiocruz",
  "total": 6
}
```

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1695 demo
./bin/ara1695 explore exemplo/institutes.json
./bin/ara1695 grafico assets/grafico.svg
./bin/ara1695 serve   # http://127.0.0.1:16950
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1695","porta":16950}`
- `GET /api/demo` → deterministic offline demo summary
- `POST /api/explore` → JSON body like `exemplo/institutes.json`

## Pruebas

`make test` / `make check` — core logic, API handler, trilingual dictionaries with identical EN/PT/ES keys, README links, and a byte-for-byte chart diff.

## Privacidad

Local-first: binds only `127.0.0.1:16950`, no cloud, no CDN, no telemetry, no external calls. Your data never leaves your machine.

## Límites honestos

Las puntuaciones son una ayuda de cuaderno según los números ingresados, no una clasificación oficial de institutos.

MIT © 2026 allyxzs
