# ARA 1815 · Jet Lag Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Ajuste o relógio do corpo antes que o avião ajuste.**

Interface trilíngue (inglês padrão, português, espanhol) com seletor EN/PT/ES visível e preferência salva em `localStorage`.

## O que faz

Cronograma de ajuste ao jet lag por direção e fusos cruzados: deslocamento do sono antes da viagem, dias estimados de adaptação, orientação de exposição à luz e plano dia a dia de acordar/dormir.

## Demo (determinística, offline, dados fictícios)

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

## Print

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). O servidor escuta só em `127.0.0.1:18150` — sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão).

```console
./bin/ara1815 demo
./bin/ara1815 plan exemplo/voo.json
./bin/ara1815 grafico assets/grafico.svg
./bin/ara1815 serve   # http://127.0.0.1:18150
make check
```

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1815","porta":18150}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/plan` → JSON body like `exemplo/voo.json`, JSON result

## Testes

```console
make check
```

Core logic, the trilingual dictionaries (same key set in EN/PT/ES), the linked READMEs, the deterministic demo and the chart diff are all covered.

## Privacidade

Tudo roda na sua máquina. As entradas são calculadas em memória e nunca enviadas a lugar nenhum; não há conta, telemetria, CDN nem requisição externa.

## Limites honestos

Limites honestos: isto é um cronograma simples de regra prática (cerca de um dia por fuso para leste, mais rápido para oeste), não é orientação médica. Distúrbios do sono, medicação e condições de saúde precisam de um profissional.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
