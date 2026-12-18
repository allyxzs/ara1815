# ARA 1815 · Jet Lag Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Shift the body clock before the plane does.**

Trilingual interface (English default, Português, Español) with a visible EN/PT/ES selector and the preference saved in `localStorage`.

## What it does

Jet lag adjustment schedule by direction and time zones crossed: pre-trip sleep shifting, estimated adjustment days, light-exposure guidance and a day-by-day wake/sleep plan.

## Demo (deterministic, offline, fictional data)

```console
$ ./bin/ara1815 demo
{
  "direction": "east",
  "zones": 12,
  "adjustDays": 12,
  "shiftPerDayMin": 60,
  "light": "morning",
  "schedule": [
    {
      "day": -3,
      "wake": 6,
      "sleep": 22,
      "shiftHours": 1
    },
    {
      "day": -2,
      "wake": 5,
      "sleep": 21,
      "shiftHours": 2
    },
    {
      "day": -1,
      "wake": 4,
      "sleep": 20,
      "shiftHours": 3
    },
    {
      "day": 0,
      "wake": 15,
      "sleep": 7,
      "shiftHours": 4
    },
    {
      "day": 1,
      "wake": 14,
      "sleep": 6,
      "shiftHours": 5
    },
    {
      "day": 2,
      "wake": 13,
      "sleep": 5,
      "shiftHours": 6
    },
    {
      "day": 3,
      "wake": 12,
      "sleep": 4,
      "shiftHours": 7
    },
    {
      "day": 4,
      "wake": 11,
      "sleep": 3,
      "shiftHours": 8
    },
    {
      "day": 5,
      "wake": 10,
      "sleep": 2,
      "shiftHours": 9
    },
    {
      "day": 6,
      "wake": 9,
      "sleep": 1,
      "shiftHours": 10
    },
    {
      "day": 7,
      "wake": 8,
      "sleep": 0,
      "shiftHours": 11
    },
    {
      "day": 8,
      "wake": 7,
      "sleep": 23,
      "shiftHours": 12
    },
    {
      "day": 9,
      "wake": 7,
      "sleep": 23,
      "shiftHours": 12
    },
    {
      "day": 10,
      "wake": 7,
      "sleep": 23,
      "shiftHours": 12
    },
    {
      "day": 11,
      "wake": 7,
      "sleep": 23,
      "shiftHours": 12
    },
    {
      "day": 12,
      "wake": 7,
      "sleep": 23,
      "shiftHours": 12
    }
  ],
  "verdict": "strong",
  "recommendations": [
    "pre",
    "anchor",

  …
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## How to run

Requires Rust (cargo). The server binds only to `127.0.0.1:18150` — no account, no telemetry, no external network, zero dependencies (standard library only).

```console
./bin/ara1815 demo
./bin/ara1815 plan exemplo/voo.json
./bin/ara1815 grafico assets/grafico.svg
./bin/ara1815 serve   # http://127.0.0.1:18150
make check
```

## API (local only)

- `GET /api/health` → `{"ok":true,"agente":"ara1815","porta":18150}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/plan` → JSON body like `exemplo/voo.json`, JSON result

## Tests

```console
make check
```

Core logic, the trilingual dictionaries (same key set in EN/PT/ES), the linked READMEs, the deterministic demo and the chart diff are all covered.

## Privacy

Everything runs on your machine. Inputs are computed in memory and never sent anywhere; there is no account, telemetry, CDN or external request.

## Honest limits

Honest limits: this is a simple rule-of-thumb schedule (about one day per zone eastbound, faster westbound), not medical advice. Sleep disorders, medication and health conditions need a clinician.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
