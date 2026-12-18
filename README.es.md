# ARA 1815 · Jet Lag Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Ajusta el reloj corporal antes de que lo haga el avión.**

Interfaz trilingüe (inglés por defecto, portugués, español) con selector EN/PT/ES visible y preferencia guardada en `localStorage`.

## Qué hace

Horario de ajuste al jet lag por dirección y husos cruzados: desplazamiento del sueño antes del viaje, días estimados de adaptación, guía de exposición a la luz y plan día a día de despertar/dormir.

## Demo (determinista, sin conexión, datos ficticios)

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

## Captura

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

Requiere Rust (cargo). El servidor escucha solo en `127.0.0.1:18150` — sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar).

```console
./bin/ara1815 demo
./bin/ara1815 plan exemplo/voo.json
./bin/ara1815 grafico assets/grafico.svg
./bin/ara1815 serve   # http://127.0.0.1:18150
make check
```

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1815","porta":18150}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/plan` → JSON body like `exemplo/voo.json`, JSON result

## Pruebas

```console
make check
```

Core logic, the trilingual dictionaries (same key set in EN/PT/ES), the linked READMEs, the deterministic demo and the chart diff are all covered.

## Privacidad

Todo funciona en tu máquina. Las entradas se calculan en memoria y nunca se envían a ningún sitio; no hay cuenta, telemetría, CDN ni peticiones externas.

## Límites honestos

Límites honestos: esto es un horario simple de regla práctica (aprox. un día por huso hacia el este, más rápido hacia el oeste), no es consejo médico. Trastornos del sueño, medicación y condiciones de salud necesitan un profesional.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
