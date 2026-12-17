<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1219" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1219" width="120"></p>

# ARA 1219 — Simulador de Logística

**Teste cenários de frete e custos de logística com suas premissas — ordenados do mais barato, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1219/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1219 é um painel simulador de frete: para cada cenário de rota que você fornece, ele custeia o frete (`distanceKm × ratePerKm`), o combustível (litros de `distanceKm / consumptionKmPerLiter`, ao preço `fuelPricePerLiter`), pedágios e outros custos, e deriva o total, o custo por kg, o custo por km e uma sensibilidade (total se o combustível subir 10%). Os cenários são ordenados do mais barato, com destaque para o menor total, o menor custo por kg, o total médio e a diferença entre extremos.

- Ranking de cenários com composição empilhada do custo (frete / combustível / pedágios / outros)
- Sensibilidade: o que um choque de +10% no combustível faz com cada cenário
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código
- Valores monetários na moeda que você fornecer — nada é buscado fora

## Interface

![ARA 1219](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Requer Rust (cargo, sem crates externas) e, só para regenerar imagens, Python 3 com PIL.

```sh
make demo        # demo determinística offline
make serve       # painel web em http://127.0.0.1:12190
./bin/ara1219 simulate exemplo/cenarios.json
./bin/ara1219 demo --lang pt   # en | pt | es
./bin/ara1219 --version
```

## Demo determinística

Cenários fictícios, data de referência fixa 2026-12-17, mesma saída a cada execução:

```text
ARA 1219 — Logistics Simulator (demo, 2026-12-17)
1. Regional Short Haul    total   1286.39 | freight   828.00 fuel   274.39 (43.90 L) tolls   64.00 other  120.00 | per kg 0.3216 per km 7.1466 | fuel +10% -> 1313.83 (+27.44)
2. Capital to Port        total   2821.63 | freight  1596.00 fuel   800.63 (131.25 L) tolls  185.00 other  240.00 | per kg 0.2351 per km 6.7182 | fuel +10% -> 2901.69 (+80.06)
3. Backhaul Opportunity   total   3272.67 | freight  1856.00 fuel  1066.67 (177.78 L) tolls  150.00 other  200.00 | per kg 0.3636 per km 5.1135 | fuel +10% -> 3379.33 (+106.67)
4. Capital to Inland Hub  total   4668.00 | freight  2652.00 fuel  1326.00 (222.86 L) tolls  310.00 other  380.00 | per kg 0.3112 per km 5.9846 | fuel +10% -> 4800.60 (+132.60)
5. Long Haul North        total   8295.83 | freight  4422.50 fuel  2803.33 (483.33 L) tolls  420.00 other  650.00 | per kg 0.4609 per km 5.7213 | fuel +10% -> 8576.17 (+280.33)
5 scenarios · cheapest Regional Short Haul · cheapest per kg Capital to Port · mean total 4068.90 · spread 7009.44
```

Repare: o menor total (Regional Short Haul) não é o menor custo por kg (Capital to Port) — o painel mostra os dois.

## Exemplo de entrada

`exemplo/cenarios.json` — um array JSON puro de cenários também é aceito. Obrigatório por cenário: `name`, `distanceKm`, `weightKg`, `ratePerKm`, `fuelPricePerLiter`, `consumptionKmPerLiter`. `tolls` e `otherCosts` assumem 0 se omitidos.

```json
{"scenarios": [{"name": "Capital to Port", "distanceKm": 420, "weightKg": 12000,
  "ratePerKm": 3.8, "fuelPricePerLiter": 6.1, "consumptionKmPerLiter": 3.2,
  "tolls": 185, "otherCosts": 240}]}
```

## API local

O servidor escuta só em `127.0.0.1:12190`.

| Rota | Descrição |
|---|---|
| `GET /` | Painel simulador trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1219","porta":12190}` |
| `GET /api/demo` | Simulação da demo em JSON |
| `POST /api/simulate` | Corpo `{"scenarios":[...]}` → custeio ordenado em JSON |

## Testes

```sh
make check   # cargo test + diff do gráfico + demo + simulate no exemplo
```

9 testes de integração: ranking da demo e menores custos, matemática exata do custeio, sensibilidade +10% de combustível, erros de validação, leitura do exemplo e saída JSON, array puro/campos opcionais, gráfico determinístico, página trilíngue (3 dicionários, mesmo conjunto de chaves, seletor, localStorage) e os 3 READMEs linkados.

## Privacidade

Local e privado por desenho: sem chamadas de rede, sem CDN, sem telemetria, sem crates externas. Seus cenários e custos nunca saem da sua máquina; o servidor escuta só em `127.0.0.1`.

## Limites honestos

Simulação a partir de premissas que você fornece, na sua moeda. Não é cotação real de transportadora nem aconselhamento financeiro: não conhece preços vivos de combustível, impostos, seguro, regras de carga, prazos nem disponibilidade de transportadoras. Confirme preços e condições com as transportadoras antes de embarcar.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
