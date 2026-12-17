![ARA 1047 demo](assets/demo.gif)

# ARA 1047 — Atlas de Água Potável

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![logo](assets/logo.svg)

**Um mapa hídrico clicável com fichas de qualidade.** Rust · local/private · `127.0.0.1:10470` · EN/PT/ES

## O que faz

ARA 1047 mapeia dados e lugares de água potável: nascentes, poços, torneiras, reservatórios e chafarizes numa grade clicável, cada um com ficha de qualidade (índice, cloro, pH, turbidez, data da coleta), além de filtros e estatísticas-resumo.

## Como rodar

Demo determinística offline:

```sh
./bin/ara1047 demo
```

```json
{"reference_date":"2026-12-17","count":10,"avg_quality":75.9,"good":4,"fair":4,"poor":2,"best_id":"s01","sources":[{"id":"s01","name":"Fonte da Serra","kind":"spring","x":14,"y":22,"quality":94,"band":"good","chlorine_mg_l":0,"ph":7.1,"turbidity_ntu":0.4,"sampled":"2026-12-10"},{"id":"s02","name":"Poço Central","kind":"well","x":34,"y":58,"quality":81,"band":"fair","chlorine_mg_l":0.3,"ph":7.4,"turbidity_ntu":0.9,"sampled":"2026-12-09"},{"id":"s03","name":"Torneira da Praça","kind":"tap","x":52,"y":40,"quality":88,"band":"good","chlorine_mg_l":0.6,"ph":7.2,"turbidity_ntu":0.6,"sampled":"2026-12-11"},{"id":"s04","name":"Reservatório Norte","kind":"reservoir","x":72,"y":18,"quality":76,"band":"fair","chlorine_mg_l":0.5,"ph":7.6,"turbidity_ntu":1.8,"sampled":"2026-12-08"},{"id":"s05","name":"Chafariz do Parque","kind":"fountain","x":63,"y":70,"quality":58,"band":"poor","chlorine_mg_l":0.1,"ph":7.9,"turbidity_ntu":3.4,"sampled":"2026-12-07"},{"id":"s06","name":"Nascente do Vale","kind":"spring","x":24,"y":82,"quality":91,"band":"good","chlorine_mg_l":0,"ph":6.9,"turbidity_ntu":0.5,"sampled":"2026-12-10"},{"id":"s07","name":"Poço da Escola","kind":"well","x":84,"y":55,"quality":69,"band":"fair","chlorine_mg_l":0.2,"ph":7.8,"turbidity_ntu":2.6,"sampled":"2026-12-06"},{"id":"s08","name":"Torneira do Mercado","kind":"tap","x":45,"y":85,"quality":85,"band":"good","chlorine_mg_l":0.7,"ph":7.3,"turbidity_ntu":0.7,"sampled":"2026-12-11"},{"id":"s09","name":"Reservatório Sul","kind":"reservoir","x":88,"y":86,"quality":73,"band":"fair","chlorine_mg_l":0.4,"ph":7.5,"turbidity_ntu":2.1,"sampled":"2026-12-08"},{"id":"s10","name":"Fonte Antiga","kind":"fountain","x":8,"y":48,"quality":44,"band":"poor","chlorine_mg_l":0,"ph":8.2,"turbidity_ntu":5.8,"sampled":"2026-12-05"}]}
```

Comando principal com o exemplo incluso:

```sh
./bin/ara1047 map exemplo/filtro.json
```

Interface web (inglês padrão, seletor EN/PT/ES, preferência salva):

```sh
./bin/ara1047 serve   # http://127.0.0.1:10470
```

Print:

![print](assets/print.png)

Gráfico gerado pelo próprio código (comando `grafico`):

![grafico](assets/grafico.svg)

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1047","porta":10470}`
- `GET /api/demo`
- `POST /api/map` with the same JSON shape as `exemplo/filtro.json`

## Testes

```sh
make check
```

`make check` roda os testes (incluindo cobertura trilíngue de UI/READMEs), regenera `assets/grafico.svg` e compara, e executa a demo e o comando principal no exemplo.

## Privacidade

Roda só em `127.0.0.1:10470`. Sem nuvem, sem telemetria, sem requisições externas, só biblioteca padrão, zero dependências. Seus dados nunca saem da sua máquina.

## Limites honestos

O atlas incluso usa pontos demo fictícios e fixos; o índice de qualidade é uma pontuação local simples, não classificação oficial. Para segurança real da água, consulte a concessionária/vigilância sanitária e resultados laboratoriais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
