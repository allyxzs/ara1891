<p align="center"><img src="assets/demo.gif" alt="ARA 1891 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1891 logo" width="120"></p>

# ARA 1891 — Planificador de Viaje de Afición Visitante

**Logística del sector visitante: salida, fan zone, entradas y la vuelta — desde tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1891/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1891 planifica viajes a partidos fuera de casa: tiempo de carretera desde la distancia, hora de salida para llegar a la fan zone antes del pitido, la hora de volver a casa, si conviene pernoctar, coste del grupo y riesgo de agotar por la demanda del sector visitante.

- Panel oscuro premium con metáfora, paleta e interacción propias
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo offline determinista
- Gráfico SVG generado por el propio código, reproducible byte a byte

## Interfaz

![ARA 1891](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust (cargo), sin crates externos)

```bash
./bin/ara1891 demo
./bin/ara1891 plan exemplo/matches.json
./bin/ara1891 grafico assets/grafico.svg
./bin/ara1891 serve   # http://127.0.0.1:18910
make check
```

## Demo determinista

```text
ARA 1891 — Sports Away Trip Planner (demo, 2026-12-18)
- North City (away)        depart 13:00 · fan zone 17:45 · home 02:30 · per fan 113.00 · group 452.00 · selling fast · OVERNIGHT
- Harbor United (away)     depart 11:30 · fan zone 14:00 · home 20:30 · per fan 72.00 · group 288.00 · steady
- Mountain Rovers (away)   depart 11:45 · fan zone 19:00 · home 06:15 · per fan 162.00 · group 648.00 · steady · OVERNIGHT
- Capital FC (away)        depart 12:30 · fan zone 16:30 · home 00:30 · per fan 115.00 · group 460.00 · sell-out likely
4 away matches · group 4 · 2 overnight · riskiest tickets Capital FC · cheapest group total 288.00
```

## Entrada de ejemplo

Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente offline — mira [`exemplo/`](exemplo/).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1891","porta":18910}` |
| GET | `/api/demo` | plan de la demo determinista en JSON |
| POST | `/api/plan` | tu entrada JSON, con la misma forma que el ejemplo |

## Pruebas

`make check` — pruebas unitarias/de integración (incluyendo paridad de diccionarios EN/PT/ES y los tres README), demo, comando en el ejemplo y diff byte a byte del gráfico.

## Privacidad

Local-first: el servidor escucha solo en 127.0.0.1, sin cuenta, sin telemetría, sin CDN y sin llamadas de red externas. Tu entrada nunca sale de tu máquina.

## Límites honestos

Compra entradas solo por canales oficiales del club; los horarios cambian por TV y policía — revisa antes de viajar. Los partidos de la demo son ficticios.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
