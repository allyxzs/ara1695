# ARA 1695 · Caderno da Ciência Brasileira

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Mapeie institutos, áreas e descobertas pelo Brasil — offline.

## O que faz

Caderno de institutos de pesquisa e descobertas brasileiras — mapa verde de laboratórios, dark premium glass UI with its own palette (`#f87171`), built in Rust with the standard library only, zero dependencies. Abra a página local, alterne EN/PT/ES (a escolha fica salva), busque/filtre os cartões, edite o JSON e execute a análise. Tudo funciona offline.

## Saída da demo (offline, dados fixos)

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

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make test` / `make check` — core logic, API handler, trilingual dictionaries with identical EN/PT/ES keys, README links, and a byte-for-byte chart diff.

## Privacidade

Local-first: binds only `127.0.0.1:16950`, no cloud, no CDN, no telemetry, no external calls. Your data never leaves your machine.

## Limites honestos

As pontuações são um auxílio de caderno a partir dos números informados, não um ranking oficial de institutos.

MIT © 2026 allyxzs
