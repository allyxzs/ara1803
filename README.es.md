<p align="center"><img src="assets/demo.gif" alt="ARA 1803 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1803 logo" width="120"></p>

# ARA 1803 — Planificador de Viajes en Tren

**Trenes interurbanos con márgenes de conexión juzgados con honestidad — transbordos ajustados marcados antes de reservar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1803/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1803 revisa un viaje en tren interurbano tramo a tramo: valida que los tramos encadenen en el tiempo, calcula el margen de cada conexión contra tu mínimo, clasifica conexiones como ajustada / ok / cómoda y totaliza viaje, espera, distancia y velocidad media con un veredicto claro.

- Línea de tiempo sobre raíles con traviesas y píldoras de margen
- Márgenes de conexión vs tu mínimo, ajustadas marcadas
- Totales de viaje/espera/distancia/velocidad media y veredicto
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1803](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1803 demo
./bin/ara1803 journey exemplo/viagem.json
./bin/ara1803 grafico assets/grafico.svg
./bin/ara1803 serve   # http://127.0.0.1:18030
make check
```

## Demo determinista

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

## Entrada de ejemplo

[`exemplo/viagem.json`](exemplo/viagem.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1803","porta":18030}` — verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/journey` | análisis principal (cuerpo JSON) |

## Pruebas

```bash
make check
```

## Privacidad

Local-first: el servidor escucha solo en `127.0.0.1:18030`, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de tu máquina.

## Límites honestos

Límites honestos: verificador local sobre trenes y horarios que tú aportas. No vende billetes, no tiene retrasos en vivo ni cambios de andén y no sustituye el horario oficial del operador ferroviario.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
