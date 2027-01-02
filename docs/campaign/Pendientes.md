# Qué mejorar en cada nivel y en qué orden

**2 de enero de 2027 · `develop` · medido sobre `ee1c00f`**

El criterio es la partida de Pablo en [La lluvia suspendida](levels/01.md): 12:08 en una primera visita, con la lista de [siete problemas](Pillars.md#what-a-real-first-visit-showed) que ahora encabeza los pilares. Esta página dice dónde aparecen esos problemas en los demás niveles y qué hacer con cada uno.

## Conclusión

1. **Empezar por 01.** Es el único con una primera visita real, así que se puede comparar el antes y el después con la misma persona.
2. **Hacer en paralelo el trabajo de enemigos.** Ocho niveles comparten los mismos dos tipos. Sin eso, las peleas nuevas de cada mapa saldrían iguales. **Listo como sistema:** más aguante, cobertura, rodeos y brasas, dos tipos nuevos y peleas por oleadas, en [Encounters](Encounters.md). Falta usarlo en cada mapa al rehacerlo.
3. **El final de 09 ya está corregido.** El astrolabio cuelga sobre el nido y baja cuando el Simurgh queda libre.
4. Seguir con 07, 10, 08, 04, 05, 03, 06, la Corte y 02. Una persona que no conozca el nivel lo juega antes de pasar al siguiente.

## Lo comprobado, lo supuesto y lo que falta jugar

**Comprobado en Linux, compilación `release`.** Los once recorridos directos y los once con todos los solcitos terminan sin muertes. Pasan los grafos y las pruebas de barreras de los once niveles. Entre ellas está `reach_stops_at_the_garden`, así que los dos cruces indebidos de 01 que mencionaban los pilares no se reproducen ni en Windows ni acá.

| Nivel | Directo | Con todos | Enemigos vencidos en el directo | Tipos de enemigo | Jefe | Acertijos obligatorios |
|---|---:|---:|---:|---|---|---:|
| 01 | 7:48 | 8:52 | 4 | centinela, arquero | no | 5 |
| 02 | 11:17 | 14:49 | 16 | matón, tirador, perro | capitán | 7 |
| 03 | 10:37 | 12:51 | 5 | centinela, arquero | no | 7 |
| 04 | 9:02 | 10:58 | 5 | centinela, arquero | no | 5 |
| 05 | 9:21 | 12:29 | 6 | centinela, arquero | no | 6 |
| 06 | 9:27 | 11:56 | 6 | centinela, arquero | no | 7 |
| 07 | 11:01 | 13:40 | 8 | centinela, arquero | no | 8 |
| 08 | 12:11 | 13:37 | 7 | centinela, arquero | no | 8 |
| 09 | 11:50 | 14:04 | 21 | centinela, arquero, bruto | Simurgh | 10 |
| 10 | 10:09 | 17:16 | 6 | centinela, arquero | no | 9 |
| Corte | 7:35 | 8:35 | 25 | centinela, arquero, bruto | no | 3 |

Los tipos no cuentan la fauna chica. Los acertijos están contados a mano sobre la ruta directa: un tablero, una secuencia o unos bloques sobre rieles suman uno cada uno. Otra persona puede contar uno más o uno menos.

- **Ningún nivel llega al nuevo mínimo de 18 minutos** del recorrido automático. El más largo queda en 12:11.
- **Solo 09 tiene marcas para disparo, gancho o linterna.** Todos los niveles ya tienen clima propio que va cambiando, y el atuendo influye en la energía, el aire y el nado. Falta que cada rediseño coloque refugios, fuegos, sombra y agua honda para que esa elección pese en el recorrido. El 04 tiene además ráfagas que empujan.
- **La ropa todavía no cambia nada en el juego.**
- **Las arañas que caen del techo** están en 03, 05, 07 y 10. Esperan entre cuatro y seis metros arriba y bajan cuando Kaia pisa su zona, fuera de cámara. En 01 no hay ninguna, así que lo que vio Pablo pasó muy probablemente en uno de esos cuatro. En 03 aparecen en una de cada cuatro partidas guardadas. **Corregido:** ahora se las ve quietas en su lugar antes de acercarse (en la tela, colgadas o en el piso), avisan antes de moverse y se les puede disparar ahí. También los guardias de piedra con puesto están de pie desde el principio, y la gente de Marenza llega corriendo.

**Visto en capturas de la cámara de Kaia, a criterio.** En todos salvo 09 y partes de 01, la mitad inferior de la imagen es un enlosado plano y recto. En 03, 04, 05, 06 y 07 la primera imagen muestra a Kaia parada sobre un emblema del piso, sin señal de cómo llegó.

**Supuesto.** Que los siete problemas de 01 pesen parecido en los demás. Los datos lo sugieren y falta jugarlo.

**Solo se sabe con jugadores.** Cuánto dura cada nivel a ciegas, qué acertijo resulta demasiado fácil, si las peleas divierten y dónde se pierde la gente. La [planilla](qa/Playtest.csv) sigue vacía. El factor entre la persona y el recorrido automático sale de una sola partida.

## Nivel por nivel, en orden de trabajo

### 1. La lluvia suspendida (01) · rehacer el recorrido

- **Problema.** Acertijos pegados, pistas que regalan la respuesta, islas y una Kaia desaprovechada.
- **Evidencia.** 12:08 a ciegas. De las medidas a la horquilla pasan 24 segundos y de los tambores al órgano 41. Hay 4 enemigos en todo el recorrido. En `brook` se ve la terraza del molino como un bloque de roca con la cara inferior a la vista, entre postes y niebla. «Seguir el ritmo de las gotas» dice cómo resolver los tambores. La lápida de las medidas da los números cinco y tres.
- **Mejora.** Apoyar todo en el suelo de la selva: laderas, raíces y orillas entre el molino, el juncal y la higuera. Conservar el molino, las medidas y los tambores, y separarlos con una trepada larga por dentro de la higuera mientras sube el agua, una pelea con cobertura junto al molino y una zambullida que valga por sí misma. Convertir la horquilla y el órgano en algo que se recorre. Entrar por un barranco detrás de una cascada. Lluvia constante. Jefe en la copa, con la semilla después.

### 2. El castillo giratorio (07) · rehacer el lugar

- **Problema.** No se lee como un castillo y encadena tableros.
- **Evidencia.** 8 acertijos. Entre las lanzas y el reloj de campanas pasan 28 segundos. El recorrido aprieta «usar» 68 veces y salta 11. En `break` se cruza por una losa suelta con el vacío detrás.
- **Mejora.** Un castillo sobre la roca con murallas, patios, cocina, salón, capilla y cisterna. Dejar el juego de la torre, los blasones y el faro. Cambiar lanzas y campanas por infiltración en la muralla, una pelea grande en el patio y la trepada exterior de la torre con viento. Caballero con astas en el salón y la torre de marfil después.

### 3. La ciudad bajo las raíces (10) · el jefe ya existe

- **Problema.** La ciudad es hermosa de lejos y por dentro es una fila de máquinas con manijas.
- **Evidencia.** 9 acertijos en la ruta directa, la mayor cantidad después de 09. Entre los dos tableros de la torre de viento pasan 21 segundos. «Bajá la cesta vacía» y «Soltá los barriletes quietos» son la solución escrita. El directo no bucea nunca.
- **Mejora.** El Jaguar del Pozo, sus crías y los guerreros ya están programados y solo aparecen en la arena de pruebas: colocarlos en el pozo, con el sello después. Dejar un acertijo por distrito. Usar los techos y las raíces para moverse entre barrios y hacer que escapar del agua que sube sea una escena. Romper los enlosados con raíces, hundimientos y canales.

### 4. La isla de cristal negro (08) · demasiados paneles

- **Problema.** Es el nivel con más máquinas de tablero, una detrás de otra.
- **Evidencia.** 8 acertijos, con dos versiones del mismo juego de persianas y dos del trasvase. 69 usos contra 6 saltos. Las terrazas y puentes se ven como placas rectas en `forge`, `over` y `bridges`.
- **Mejora.** Dejar un juego de persianas y un trasvase. La colada pasa a ser una carrera sobre placas que se enfrían. Tubos de lava para trepar y bucear, pelea con cobertura en la fundición, suelo de lava rota y ceniza. Salamandra como jefe y la lente negra después.

### 5. El coro del deshielo (04) · poco movimiento en un lugar que lo pide

- **Problema.** La montaña se cruza caminando por plataformas de piedra y madera.
- **Evidencia.** 5 acertijos y 5 enemigos en 9 minutos. El viento que empuja existe en tres tramos cortos.
- **Mejora.** Ladera nevada y cuevas de hielo en lugar de tarimas. Descenso por el hielo, carreras entre refugios, trepada en el glaciar con la cuerda. Ventisca que dé sentido al atuendo de invierno, con fuegos para recuperarse. Carnero de hielo y la campanilla después.

### 6. Casas de aire (05) · el agua todavía no es protagonista

- **Problema.** Las calles inundadas tienen pocos motivos para explorarse y los muelles son pisos planos.
- **Evidencia.** 6 acertijos. De la perla al faro hay 40 segundos. 6 enemigos, todos en seco.
- **Mejora.** Que la marea decida qué calles se caminan y cuáles se nadan. Recorrido de azoteas con cuerda, barrios sumergidos con peces, luz y cuartos por descubrir. Pelea en el mercado con puestos que se rompen. El cangrejo pelea a ambos lados del agua y la brújula llega después. Es el lugar natural para los trajes de buceo.

### 7. El peso del mediodía (03) · buen lugar, falta peligro

- **Problema.** Salas cuadradas con un mecanismo en cada una.
- **Evidencia.** 7 acertijos, 5 enemigos y 45 usos. Es de los que más agua y balanceo tienen, y eso conviene conservarlo.
- **Mejora.** Dunas y roca entre las tumbas. La sombra como único suelo seguro en un tramo bajo el sol, una tormenta de arena, emboscada en la cantera y persecución hasta la barca. Sacar dos de los siete acertijos. Dos chacales como jefes y el remo después.

### 8. El último tren de la mina (06) · el tren tiene que jugarse

- **Problema.** La mejor promesa del nivel es una escena que se mira.
- **Evidencia.** El viaje de `cab` a `tunnel` dura 16 segundos sin control. Ordenar los vagones son unas 20 pulsaciones seguidas en la misma cabina. La nota «El vagón más cercano sale primero. Dos llamados a la misma vía anulan la orden» es la regla completa.
- **Mejora.** Ordenar los vagones a tamaño real, trepando y empujando. El viaje final con enemigos, obstáculos y el jefe sobre el tren, y el sello después. Galerías con linterna. Mantener el sumidero.

### 9. La Corte Enterrada · la mejor base de combate y movimiento

- **Problema.** Es corta y termina sin jefe.
- **Evidencia.** 7:35, con 25 enemigos y solo 3 acertijos. Trepa, usa barras, cuerda y agua: es la que mejor reparte las escenas.
- **Mejora.** No rehacerla. Agregar la zona de la linterna entre el conducto y el archivo, un tramo más bajo la arena y la serpiente en el último patio, con la semilla del árbol como cierre. Falta su ficha.

### 10. Campanas bajo el muelle (02) · redistribuir

- **Problema.** Tres acertijos juntos en la parte alta y un capitán con poca puesta en escena.
- **Evidencia.** Vela, vencejo y campanas entran en 50 segundos. Hay 36 saltos, 16 enemigos con tres papeles distintos y el hallazgo ya viene después del jefe.
- **Mejora.** Separar esos tres con una persecución por los tejados. Sótanos que se inundan. Capitán en tres fases sobre el Aurora. Llovizna y niebla en los canales. Llegar en bote.

### Aparte. El cielo en pedazos (09) · retoques

- **Hecho.** La reliquia se toma después del jefe, en su nido. Las partidas que ya la tenían la conservan y solo les queda la pelea. Lo cubre una prueba automática.
- **Problema.** El tramo del medio sigue cargado de instrumentos.
- **Evidencia.** Estanque, rueda y luna caen en 50 segundos. Dura 11:50, lejos de los 18.
- **Mejora.** Cronometrar una primera visita antes de agregar algo. Si queda corto, poner movimiento entre los instrumentos, no más instrumentos.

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
git log --oneline ee1c00f..HEAD -- src docs/campaign tools/check_level.py
python tools/check_level.py
cargo run --release --locked -- --playtest orrery --lang es-AR
python tools/check_level.py 09 --play
python tools/check_level.py 09 --full
```

`--playtest` usa una sesión temporal. Para otro mapa usar la clave de la primera columna con Cargo y el número de la ficha con Python. La Corte usa `court` y la casa `home`. Abrir el `index.html` de la carpeta que imprime el script. En `--play`, los recorridos `direct` y `return` cambian a la vez de itinerario y calidad. Para aislar un cambio gráfico comparar el mismo marcador entre compilaciones con la [guía de recorridos](routes/README.md).

Al cerrar cada mapa, actualizar su ficha y su ruta, registrar las [pruebas a ciegas](qa/README.md) y anotar evidencias y pendientes en una copia de [Signoff.csv](qa/Signoff.csv) y publicar en `develop`. Mantener las capturas de revisión en `target/` o `dist/`.
