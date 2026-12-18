<p align="center"><img src="assets/demo.gif" alt="ARA 1891 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1891 logo" width="120"></p>

# ARA 1891 — Planejador de Viagem de Torcida Visitante

**Logística do setor visitante: saída, fan zone, ingressos e a volta — da sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1891/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1891 planeja viagens para jogos fora de casa: tempo de estrada a partir da distância, horário de saída para chegar à fan zone antes do apito, a hora de voltar para casa, se vale pernoitar, custo do grupo e risco de esgotar pela demanda do setor visitante.

- Dashboard escuro premium com metáfora, paleta e interação próprias
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística
- Gráfico SVG gerado pelo próprio código, reproduzível byte a byte

## Interface

![ARA 1891](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust (cargo), sem crates externas)

```bash
./bin/ara1891 demo
./bin/ara1891 plan exemplo/matches.json
./bin/ara1891 grafico assets/grafico.svg
./bin/ara1891 serve   # http://127.0.0.1:18910
make check
```

## Demo determinística

```text
ARA 1891 — Sports Away Trip Planner (demo, 2026-12-18)
- North City (away)        depart 13:00 · fan zone 17:45 · home 02:30 · per fan 113.00 · group 452.00 · selling fast · OVERNIGHT
- Harbor United (away)     depart 11:30 · fan zone 14:00 · home 20:30 · per fan 72.00 · group 288.00 · steady
- Mountain Rovers (away)   depart 11:45 · fan zone 19:00 · home 06:15 · per fan 162.00 · group 648.00 · steady · OVERNIGHT
- Capital FC (away)        depart 12:30 · fan zone 16:30 · home 00:30 · per fan 115.00 · group 460.00 · sell-out likely
4 away matches · group 4 · 2 overnight · riskiest tickets Capital FC · cheapest group total 288.00
```

## Entrada de exemplo

Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline — veja [`exemplo/`](exemplo/).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1891","porta":18910}` |
| GET | `/api/demo` | plano da demo determinística em JSON |
| POST | `/api/plan` | sua entrada JSON, no mesmo formato do exemplo |

## Testes

`make check` — testes unitários/de integração (incluindo paridade dos dicionários EN/PT/ES e os três READMEs), demo, comando no exemplo e diff byte a byte do gráfico.

## Privacidade

Local-first: o servidor escuta só em 127.0.0.1, sem conta, sem telemetria, sem CDN e sem chamada de rede externa. Sua entrada nunca sai da sua máquina.

## Limites honestos

Compre ingressos só pelos canais oficiais do clube; horários mudam por TV e policiamento — confira antes de viajar. Os jogos da demo são fictícios.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
