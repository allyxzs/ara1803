<p align="center"><img src="assets/demo.gif" alt="ARA 1803 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1803 logo" width="120"></p>

# ARA 1803 — Planejador de Viagens de Trem

**Trens intermunicipais com margens de conexão julgadas com honestidade — baldeações apertadas sinalizadas antes de reservar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1803/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1803 confere uma viagem de trem intermunicipal trecho a trecho: valida que os trechos encadeiam no tempo, calcula a margem de cada conexão contra o seu mínimo, classifica conexões como apertada / ok / confortável e totaliza viagem, espera, distância e velocidade média com um veredito claro.

- Linha do tempo sobre trilhos com dormentes e pílulas de margem
- Margens de conexão vs seu mínimo, apertadas sinalizadas
- Totais de viagem/espera/distância/velocidade média e veredito
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1803](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1803 demo
./bin/ara1803 journey exemplo/viagem.json
./bin/ara1803 grafico assets/grafico.svg
./bin/ara1803 serve   # http://127.0.0.1:18030
make check
```

## Demo determinística

```text
ARA 1803 — Train Journey Planner (demo, 2026-12-18)
07:10 -> 13:05 · 3 legs
IC 721   Alvorada 07:10 -> Vale Verde 09:05 · 115 min · 210 km · platform 3
  connection at Vale Verde: buffer 30 min (comfortable)
IC 845   Vale Verde 09:35 -> Porto Alto 11:20 · 105 min · 180 km · platform 1
  connection at Porto Alto: buffer 12 min (tight)
RE 112   Porto Alto 11:32 -> Serra Clara 13:05 · 93 min · 150 km · platform 5
total 355 min (ride 313 + waiting 42) · 540 km · avg 103.5 km/h · min buffer 12 min · 1 tight
```

## Entrada de exemplo

[`exemplo/viagem.json`](exemplo/viagem.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1803","porta":18030}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/journey` | análise principal (corpo JSON) |

## Testes

```bash
make check
```

## Privacidade

Local-first: o servidor escuta só em `127.0.0.1:18030`, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Limites honestos: conferente local sobre trens e horários que você fornece. Não vende passagens, não tem atrasos ao vivo nem troca de plataforma e não substitui a tabela oficial da operadora ferroviária.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
