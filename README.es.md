![ARA 1047 demo](assets/demo.gif)

# ARA 1047 — Atlas de Agua Potable

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![logo](assets/logo.svg)

**Un mapa hídrico clicable con fichas de calidad.** Rust · local/private · `127.0.0.1:10470` · EN/PT/ES

## Qué hace

ARA 1047 mapea datos y lugares de agua potable: manantiales, pozos, grifos, embalses y fuentes en una cuadrícula clicable, cada uno con ficha de calidad (índice, cloro, pH, turbidez, fecha de muestreo), además de filtros y estadísticas resumen.

## Cómo ejecutarlo

Demo determinista sin conexión:

```sh
./bin/ara1047 demo
```

```json
{"reference_date":"2026-12-17","count":10,"avg_quality":75.9,"good":4,"fair":4,"poor":2,"best_id":"s01","sources":[{"id":"s01","name":"Fonte da Serra","kind":"spring","x":14,"y":22,"quality":94,"band":"good","chlorine_mg_l":0,"ph":7.1,"turbidity_ntu":0.4,"sampled":"2026-12-10"},{"id":"s02","name":"Poço Central","kind":"well","x":34,"y":58,"quality":81,"band":"fair","chlorine_mg_l":0.3,"ph":7.4,"turbidity_ntu":0.9,"sampled":"2026-12-09"},{"id":"s03","name":"Torneira da Praça","kind":"tap","x":52,"y":40,"quality":88,"band":"good","chlorine_mg_l":0.6,"ph":7.2,"turbidity_ntu":0.6,"sampled":"2026-12-11"},{"id":"s04","name":"Reservatório Norte","kind":"reservoir","x":72,"y":18,"quality":76,"band":"fair","chlorine_mg_l":0.5,"ph":7.6,"turbidity_ntu":1.8,"sampled":"2026-12-08"},{"id":"s05","name":"Chafariz do Parque","kind":"fountain","x":63,"y":70,"quality":58,"band":"poor","chlorine_mg_l":0.1,"ph":7.9,"turbidity_ntu":3.4,"sampled":"2026-12-07"},{"id":"s06","name":"Nascente do Vale","kind":"spring","x":24,"y":82,"quality":91,"band":"good","chlorine_mg_l":0,"ph":6.9,"turbidity_ntu":0.5,"sampled":"2026-12-10"},{"id":"s07","name":"Poço da Escola","kind":"well","x":84,"y":55,"quality":69,"band":"fair","chlorine_mg_l":0.2,"ph":7.8,"turbidity_ntu":2.6,"sampled":"2026-12-06"},{"id":"s08","name":"Torneira do Mercado","kind":"tap","x":45,"y":85,"quality":85,"band":"good","chlorine_mg_l":0.7,"ph":7.3,"turbidity_ntu":0.7,"sampled":"2026-12-11"},{"id":"s09","name":"Reservatório Sul","kind":"reservoir","x":88,"y":86,"quality":73,"band":"fair","chlorine_mg_l":0.4,"ph":7.5,"turbidity_ntu":2.1,"sampled":"2026-12-08"},{"id":"s10","name":"Fonte Antiga","kind":"fountain","x":8,"y":48,"quality":44,"band":"poor","chlorine_mg_l":0,"ph":8.2,"turbidity_ntu":5.8,"sampled":"2026-12-05"}]}
```

Comando principal con el ejemplo incluido:

```sh
./bin/ara1047 map exemplo/filtro.json
```

Interfaz web (inglés por defecto, selector EN/PT/ES, preferencia guardada):

```sh
./bin/ara1047 serve   # http://127.0.0.1:10470
```

Captura:

![print](assets/print.png)

Gráfico generado por el propio código (comando `grafico`):

![grafico](assets/grafico.svg)

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1047","porta":10470}`
- `GET /api/demo`
- `POST /api/map` with the same JSON shape as `exemplo/filtro.json`

## Pruebas

```sh
make check
```

`make check` ejecuta las pruebas (incluida la cobertura trilingüe de UI/READMEs), regenera `assets/grafico.svg` y lo compara, y ejecuta la demo y el comando principal con el ejemplo.

## Privacidad

Corre solo en `127.0.0.1:10470`. Sin nube, sin telemetría, sin peticiones externas, solo biblioteca estándar, cero dependencias. Tus datos nunca salen de tu máquina.

## Límites honestos

El atlas incluido usa puntos demo ficticios y fijos; el índice de calidad es una puntuación local simple, no una clasificación oficial. Para seguridad real del agua, consulta a la empresa de agua/autoridad sanitaria y resultados de laboratorio.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
