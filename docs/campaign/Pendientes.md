# Qué retomar después del clima y el renderizado

**2 de enero de 2027 · `develop` · referencia `955f8b7`**

Las once expediciones posteriores al prólogo ya tienen recorridos jugables y pruebas con controles simulados. La prioridad es comprobar qué entiende y qué decide alguien que llega por primera vez. La [planilla de QA](qa/Playtest.csv) sigue sin sesiones a ciegas registradas.

**Comprobado al redactar la guía.** Pasaron la validación de los grafos y los planos, la correspondencia de solcitos entre mapas y galería, el guardado del último solcito al revisitar, la apertura de un atlas antiguo sin alterar la partida y el acceso a casa según la partida seleccionada. La prueba de 01 se detalla abajo.

## Orden de trabajo sugerido

1. **Actualizar la referencia.** Anotar el nuevo commit de `develop` y revisar los cambios desde `955f8b7`. Esta versión ya incluye el Simurgh, el viento, los chaparrones del observatorio y mejoras del patio de casa. Consultar [qué climas admite el motor](../../src/world/weather.rs) y [qué cambia según la calidad gráfica](../../src/render/tiers/) antes de planear efectos nuevos.
2. **Comprobar 09 y 01.** Usar el observatorio como referencia visual para efectos, cámara y rendimiento. En la selva, revisar primero los cruces cerrados de la sección siguiente.
3. **Empezar por el castillo (07).** El castillo todavía necesita una arquitectura que explique cómo entrar, infiltrarse y llegar a la torre. Después priorizar 01 y la Corte por duración. Probar cada rediseño con alguien que desconozca la solución antes de pasar al siguiente. Mantener el prólogo intacto y trabajar en `develop`.

### Cruces cerrados de la selva

**Sin reproducir en Windows.** [Pillars](Pillars.md) señala dos cruces indebidos en 01. En `955f8b7` el [test de las diez barreras](../../src/world/level/reach.rs) pasó en Windows con el perfil `test`. La batería normal lo omite. Repetirlo en `release` y en el entorno donde se informó el problema. Si falla, registrar el nombre del cruce y la trayectoria que imprime antes de tocar la geometría.

```powershell
cargo test --release --lib --locked reach_stops_at_the_garden -- --ignored --test-threads 1 --nocapture
```

## Recorridos y próxima decisión por nivel

Los [tiempos publicados](routes/README.md#desktop-replay-results) miden ejecución con la solución conocida, en minutos y segundos. La ruta directa omite los solcitos. La segunda los recoge todos y puede cambiar de camino. Las mediciones vienen de versiones distintas. La 09 se midió en Linux tras su rediseño y las demás en Windows. Repetirlas en la nueva versión.

La Corte y los capítulos 01, 03, 04, 05, 06 y 10 tienen **rutas directas de menos de 11 minutos**. El mínimo de [Pillars](Pillars.md) subió a 18 tras una primera visita real de 12:08 en la 01, así que **hoy no lo alcanza ningún nivel**. Aprovechar la diferencia con la ruta de secretos para localizar sectores que pasan inadvertidos. Mantener opcionales los solcitos. Los jefes propuestos en los pilares todavía admiten cambios.

| Ficha y ruta | Directa | Con todos | Qué conservar y qué probar con la cámara de Kaia |
|---|---:|---:|---|
| [09 · El cielo en pedazos](levels/09.md) · [`orrery`](routes/09.txt) | 11:50 | 14:04 | Ya tiene pico, tormenta, Simurgh y [cuatro solcitos](../../src/ui/expeditions.rs). La reliquia ahora se consigue después del Simurgh, en su nido. Queda diseñar el recorrido interior del anillo de la torre del iris. En `reflection` comprobar el reflejo desde dos ángulos. En `storm` y `vane` verificar que el viento avise, que el muro proteja y que la veleta lo calme. Las partidas guardadas con el orden anterior de la reliquia tienen su prueba automática. Falta cargar a mano una anterior al pico. |
| [07 · El castillo giratorio](levels/07.md) · [`keep`](routes/07.txt) | 11:01 | 13:40 | Asentar la fortaleza en el cabo. Conectar portería, patios, capilla, cocina, cisterna y torre sobre rodillos. Conservar los dos órdenes de los blasones. Desde `postern` probar una entrada discreta y un combate en altura. Una caída de la subida exterior debe permitir volver por el patio. |
| [01 · La lluvia suspendida](levels/01.md) · [`canopy`](routes/01.txt) | 7:48 | 8:52 | Mantener el molino y los dos afluentes. Encadenar lianas, cuerda y ramas por la higuera mientras sube el agua. Comparar `fig` y `crown` bajo lluvia y bajo la copa. Comprobar que la red permita reintentar y que se entienda adónde va el caudal. |
| [La Corte Enterrada](routes/court.md) · [`court`](routes/court.txt) | 7:35 | 8:35 | Ya funcionan la cisterna, los cruces sobre la galería y las acequias que despiertan el árbol. Darle una función a la linterna entre conducto y archivo, preparar el encuentro final y completar la ficha de diseño. Revisar `archive` y `coffer` con poca luz. Conservar los cinco solcitos. |
| [02 · Campanas bajo el muelle](levels/02.md) · [`harbour`](routes/02.txt) | 11:16 | 14:49 | La garza de bronce ya levanta dos rejas. En `heron`, `net` y `repeat` comprobar si se entiende la relación sin explicación, incluso con niebla. Aprovechar tejados para una persecución y sótanos para la marea. Desarrollar el combate del capitán en tres fases a bordo de la Aurora sin perder el trabuco ni la tercera página. |
| [03 · El peso del mediodía](levels/03.md) · [`necropolis`](routes/03.txt) | 10:37 | 12:51 | Convertir la sombra en suelo seguro que se desplaza entre tumbas. En `shadow` y `eclipse` comprobar que se lean las ranuras aun sin sombras de alta calidad. Probar una persecución hasta la barca y el regreso al nicho antes de zarpar. |
| [04 · El coro del deshielo](levels/04.md) · [`pass`](routes/04.txt) | 9:02 | 10:57 | Encadenar un descenso por hielo con carreras entre refugios. En `streamers` y `lee` verificar que se pueda anticipar el viento con nieve y sin audio. Mantener el retorno en cable y la salida por la escalera de desagüe. |
| [05 · Casas de aire](levels/05.md) · [`lagoon`](routes/05.txt) | 9:21 | 12:30 | Unir azoteas con cuerda y dejar que la marea convierta calles transitables en rutas a nado. Desde `roof` reconocer la alternativa. En `valves` y el conducto de aduana comprobar la bolsa de aire y la salida con ambas mareas. |
| [06 · El último tren de la mina](levels/06.md) · [`mine`](routes/06.txt) | 9:28 | 11:58 | Ordenar vagones a escala real trepando y empujando. Contrastar la pasarela de `trestle` con el vagón y conservar la recuperación del foso. Hacer jugable el viaje entre `cab` y `tunnel` con obstáculos y enemigos. |
| [08 · La isla de cristal negro](levels/08.md) · [`basalt`](routes/08.txt) | 12:10 | 13:37 | Acortar esperas de trasvase y colada. Ganar ese tiempo corriendo sobre placas que se enfrían. En `hammer` y `cold` verificar que vapor y ceniza dejen leer el estado del suelo y que se distinga el mar de la lava. |
| [10 · La ciudad bajo las raíces](levels/10.md) · [`roots`](routes/10.txt) | 10:09 | 17:16 | Hoy bastan dos de tres servicios para llegar al archivo. Probar primero que el tercero altere la salida sin invalidar las tres parejas. Otra posibilidad es escapar del pozo mientras sube el agua. Comparar el canal bajo con la ruta expuesta de `forum`. Desde `flood` comprobar que se pueda orientar el ascenso por la luz. |

## Qué comprobar en la siguiente versión

- **Variedad.** En cada ficha anotar la secuencia de escenas. Detectar dónde se encadenan paneles. Buscar un tramo de parkour de 60–90 segundos sin interruptores, un respiro, una pelea con flanqueo y un cierre que transforme el lugar. Probar dónde el gancho, el disparo o la linterna pueden accionar algo a distancia.
- **Recorrido.** Conservar una vista de llegada y una de regreso al mismo hito. Probar una ruta discreta con enemigos activos, otra de combate y una caída recuperable. Si una bifurcación se entiende solo leyendo el objetivo, cambiar la perspectiva o la respuesta del mecanismo. Reservar las ayudas explícitas para placas opcionales. Las plataformas flotantes son exclusivas de 09.
- **Clima y renderizado.** Repetir las mismas tomas, en la misma ruta y calidad, antes y después del cambio. Después comparar Muy baja y Alta. Mirar en movimiento la señal de la ráfaga, la protección tras un muro, el borde mojado y la salida del agua. Verificar 30 fps sostenidos en un teléfono real además de medir en PC.
- **Postales.** Las [postales de las once expediciones](Atlas-art.md#in-engine-postcards) se actualizaron en `2ac57c1`, antes de la tormenta y el Simurgh. Comparar primero la del observatorio con la escena actual. Renovar las que hayan quedado desactualizadas y comprobar que se lean en la ficha compacta sin revelar soluciones.
- **Guardado y casa.** Probar [la casa](Kaia-home.md) con la nueva golondrina, el patio de entrenamiento y la galería. Recoger el último solcito durante una revisita, volver desde pausa y retomar desde la mesa. Revisar punto de control, inventario y galería al cambiar de partida. Verificar que la primera visita al prólogo siga sin atajo y que abrir y cerrar el atlas deje intacta la partida.
- **Duración.** El objetivo es una primera visita de al menos 25 minutos, incluso para quien descifra las pistas con cierta rapidez. Para la evaluación formal, reunir [cinco primeras partidas en PC y dos táctiles aparte](Acceptance.md#c--blind-pacing-and-memory) por nivel y versión candidata. Separar exploración, reintentos, combate y desvíos. Anotar dónde se pierde la orientación y qué dedujo la persona al encontrar el regreso. Si falta tiempo de juego, conectar salas mediante un cambio físico que se vea desde ambas.

## Cómo retomar desde la raíz del proyecto

Leer la [skill compartida](../../.claude/skills/level-design/SKILL.md), los [pilares de diseño](Pillars.md) y los [criterios de aceptación](Acceptance.md). La tabla de los pilares detalla el clima y el jefe propuesto para cada lugar.

```powershell
git log --oneline 955f8b7..HEAD -- src docs/campaign tools/check_level.py
python tools/check_level.py
cargo run --release --locked -- --playtest orrery --lang es-AR
python tools/check_level.py 09 --play
python tools/check_level.py 09 --full
```

`--playtest` usa una sesión temporal. Para otro mapa usar la clave de la primera columna con Cargo y el número de la ficha con Python. La Corte usa `court` y la casa `home`. Abrir el `index.html` de la carpeta que imprime el script. En `--play`, los recorridos `direct` y `return` cambian a la vez de itinerario y calidad. Para aislar un cambio gráfico comparar el mismo marcador entre compilaciones con la [guía de recorridos](routes/README.md).

Al cerrar cada mapa, actualizar su ficha y su ruta, registrar las [pruebas a ciegas](qa/README.md) y anotar evidencias y pendientes en una copia de [Signoff.csv](qa/Signoff.csv) y publicar en `develop`. Mantener las capturas de revisión en `target/` o `dist/`.
