<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1219" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1219" width="120"></p>

# ARA 1219 — Simulador de Logística

**Prueba escenarios de flete y costos de logística con tus supuestos — ordenados del más barato, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1219/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1219 es un panel simulador de fletes: para cada escenario de ruta que aportas, costea el flete (`distanceKm × ratePerKm`), el combustible (litros de `distanceKm / consumptionKmPerLiter`, al precio `fuelPricePerLiter`), peajes y otros costos, y deriva el total, el costo por kg, el costo por km y una sensibilidad (total si el combustible sube 10%). Los escenarios se ordenan del más barato, destacando el menor total, el menor costo por kg, el total medio y la diferencia entre extremos.

- Ranking de escenarios con composición apilada del costo (flete / combustible / peajes / otros)
- Sensibilidad: qué hace un choque de +10% en el combustible con cada escenario
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código
- Valores monetarios en la moneda que aportes — nada se busca fuera

## Interfaz

![ARA 1219](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutarlo

Requiere Rust (cargo, sin crates externas) y, solo para regenerar imágenes, Python 3 con PIL.

```sh
make demo        # demo determinista sin conexión
make serve       # panel web en http://127.0.0.1:12190
./bin/ara1219 simulate exemplo/cenarios.json
./bin/ara1219 demo --lang es   # en | pt | es
./bin/ara1219 --version
```

## Demo determinista

Escenarios ficticios, fecha de referencia fija 2026-12-17, misma salida en cada ejecución:

```text
ARA 1219 — Logistics Simulator (demo, 2026-12-17)
1. Regional Short Haul    total   1286.39 | freight   828.00 fuel   274.39 (43.90 L) tolls   64.00 other  120.00 | per kg 0.3216 per km 7.1466 | fuel +10% -> 1313.83 (+27.44)
2. Capital to Port        total   2821.63 | freight  1596.00 fuel   800.63 (131.25 L) tolls  185.00 other  240.00 | per kg 0.2351 per km 6.7182 | fuel +10% -> 2901.69 (+80.06)
3. Backhaul Opportunity   total   3272.67 | freight  1856.00 fuel  1066.67 (177.78 L) tolls  150.00 other  200.00 | per kg 0.3636 per km 5.1135 | fuel +10% -> 3379.33 (+106.67)
4. Capital to Inland Hub  total   4668.00 | freight  2652.00 fuel  1326.00 (222.86 L) tolls  310.00 other  380.00 | per kg 0.3112 per km 5.9846 | fuel +10% -> 4800.60 (+132.60)
5. Long Haul North        total   8295.83 | freight  4422.50 fuel  2803.33 (483.33 L) tolls  420.00 other  650.00 | per kg 0.4609 per km 5.7213 | fuel +10% -> 8576.17 (+280.33)
5 scenarios · cheapest Regional Short Haul · cheapest per kg Capital to Port · mean total 4068.90 · spread 7009.44
```

Observa: el menor total (Regional Short Haul) no es el menor costo por kg (Capital to Port) — el panel muestra ambos.

## Ejemplo de entrada

`exemplo/cenarios.json` — también se acepta un array JSON puro de escenarios. Obligatorio por escenario: `name`, `distanceKm`, `weightKg`, `ratePerKm`, `fuelPricePerLiter`, `consumptionKmPerLiter`. `tolls` y `otherCosts` valen 0 si se omiten.

```json
{"scenarios": [{"name": "Capital to Port", "distanceKm": 420, "weightKg": 12000,
  "ratePerKm": 3.8, "fuelPricePerLiter": 6.1, "consumptionKmPerLiter": 3.2,
  "tolls": 185, "otherCosts": 240}]}
```

## API local

El servidor escucha solo en `127.0.0.1:12190`.

| Ruta | Descripción |
|---|---|
| `GET /` | Panel simulador trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1219","porta":12190}` |
| `GET /api/demo` | Simulación de la demo en JSON |
| `POST /api/simulate` | Cuerpo `{"scenarios":[...]}` → costeo ordenado en JSON |

## Pruebas

```sh
make check   # cargo test + diff del gráfico + demo + simulate en el ejemplo
```

9 pruebas de integración: ranking de la demo y menores costos, matemática exacta del costeo, sensibilidad +10% de combustible, errores de validación, lectura del ejemplo y salida JSON, array puro/campos opcionales, gráfico determinista, página trilingüe (3 diccionarios, mismo conjunto de claves, selector, localStorage) y los 3 READMEs enlazados.

## Privacidad

Local y privado por diseño: sin llamadas de red, sin CDN, sin telemetría, sin crates externas. Tus escenarios y costos nunca salen de tu máquina; el servidor escucha solo en `127.0.0.1`.

## Límites honestos

Una simulación a partir de supuestos que aportas, en tu moneda. No es una cotización real de transportista ni asesoramiento financiero: no conoce precios vivos de combustible, impuestos, seguro, reglas de carga, plazos ni disponibilidad de transportistas. Confirma precios y condiciones con los transportistas antes de enviar.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
