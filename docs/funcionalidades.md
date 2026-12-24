# Funcionalidades de Noctiris

[Hoja de ruta](../ROADMAP.md) · [Contrato del prototipo](../README.md) · [Arquitectura](0001-arquitectura.md)

Cada ficha describe lo que podrá comprobar una persona. Las tareas y las personas responsables se gestionan en GitHub.

## F01 · Consultar el inicio de sesión · 0.2

**Pregunta** · ¿Qué configuraciones de inicio puede leer Noctiris en mi cuenta?

- Windows cubre los valores con nombre de Run del usuario actual. Arch Linux cubre los archivos .desktop de autoinicio XDG del usuario dentro de los límites documentados.
- La pantalla distingue demo, Windows y Linux. Una fuente vacía, una lectura fallida y una lectura con omisiones se presentan de forma diferenciada.
- La aplicación no ejecuta las entradas. Un archivo desactivado puede estar presente.

**Prueba de aceptación** · Con una fuente vacía se muestra el estado vacío. Si falla la siguiente lectura, el usuario ve el error y conserva el último resultado válido. Si falla la primera, puede reintentar.

## F02 · Comparar dentro de una sesión · 0.2

**Pregunta** · ¿Qué cambió desde que tomé la referencia?

La primera lectura válida establece la referencia. Las siguientes distinguen altas, modificaciones, retiradas y entradas sin cambios. Se puede filtrar el resultado y tomar una nueva referencia. Cerrar la aplicación termina la sesión.

**Prueba de aceptación** · En la demo, simular cambios muestra una alta, una modificación y una retirada. «Solo cambios» presenta tres filas. Al reiniciar la demo vuelven los datos de partida. En una fuente completa sin variaciones, dos lecturas dan cero cambios. Si alguna lectura omite archivos, se aplica F03.

## F03 · Interpretar lecturas incompletas · Propuesta 0.3

**Pregunta** · ¿Ha desaparecido una entrada o ha dejado de ser legible?

Ejemplo ficticio. La referencia incluye Faro.desktop. La lectura siguiente omite un archivo y deja de mostrar Faro.desktop. El contador no permite atribuir la omisión a un archivo concreto, así que Faro queda como ausencia por confirmar.

El estado de una entrada depende de las omisiones de cada lectura:

| Referencia | Lectura actual | Falta una entrada | Aparece una entrada |
| --- | --- | --- | --- |
| Completa | Completa | Retirada | Nueva |
| Completa | Con omisiones | Ausencia por confirmar | Nueva |
| Con omisiones | Completa | Retirada | Alta por confirmar |
| Con omisiones | Con omisiones | Ausencia por confirmar | Alta por confirmar |

«Modificada» y «Sin cambios» siempre están confirmadas, porque la entrada se ha leído las dos veces. Lo que está por confirmar tiene su propio total.

- Cada lectura se compara con la referencia, no con la lectura anterior. Una retirada confirmada puede pasar a «por confirmar» si la lectura siguiente omite archivos.
- Un alta por confirmar no se aclara volviendo a leer. Una referencia nueva solo ayuda si ya no omite archivos.
- El lector de Windows nunca omite: lee todo o falla. Allí estos estados solo se ven en la demo.
- El lector de Linux indica en `omitted` el nombre y el motivo de cada archivo omitido. El panel todavía no usa esos datos: solo cuenta cuántos son, así que no puede aclarar si una entrada que falta es la que se ha omitido.

Casos que hay que comprobar:

| Situación | Resultado esperado |
| --- | --- |
| Referencia y captura completas, falta Faro | Retirada confirmada respecto a la referencia. |
| La captura omite archivos y falta Faro | Ausencia por confirmar, excluida del total de retiradas confirmadas. |
| La referencia tenía omisiones y ahora aparece una entrada | Alta por confirmar, excluida del total de altas confirmadas. |
| Fallo de lectura | Se conserva el último resultado válido. |
| Nueva lectura completa con referencia completa | Se recalculan los estados y desaparecen las dudas resueltas. |

**Prueba de aceptación** · Verificar los cinco casos con datos ficticios. En la demo, «Simular archivo omitido» muestra dos ausencias por confirmar y ninguna retirada. La lista, los contadores, el resumen y el filtro coinciden. El estado se entiende sin depender del color.

## F04 · Ampliar el inventario · Propuesta 0.4

**Pregunta** · ¿Qué está ejecutándose y qué está instalado?

Presentar dos listados con origen y cobertura por plataforma. Un proceso activo no implica una instalación registrada. Una aplicación instalada puede estar cerrada. Excluir argumentos de ejecución y acciones de control.

**Prueba de aceptación** · En un ejemplo con una aplicación instalada y cerrada y otra portátil en ejecución, cada vista muestra únicamente lo observado. Si una fuente falla, la otra conserva su resultado.

## F05 · Recordar una referencia · Propuesta 0.5

**Pregunta** · ¿Qué ha cambiado desde la última vez que abrí Noctiris?

El usuario elige si desea guardar una referencia local, puede ver su fecha y borrarla. Antes de programarlo, documentar la comparación entre sesiones, los datos necesarios y las reglas de borrado. Las etiquetas temporales actuales no sirven para comparar sesiones distintas.

**Prueba de aceptación** · Sin activar la función, al reiniciar se parte de cero. Con la opción activa se recupera una referencia válida. Al borrarla y reabrir, deja de estar disponible. Una referencia incompatible produce una explicación y permite empezar de nuevo.

## F06 · Saber qué se ha leído y cuándo · Propuesta 0.3

**Pregunta** · ¿Qué parte de mi equipo estoy viendo, de qué hora es y qué pasa si cierro la ventana?

- Junto al resultado, el panel explica con palabras corrientes qué lista se ha leído y qué queda fuera. El distintivo técnico se mantiene.
- Muestra la hora de la referencia y la de la última lectura válida. Si no son de hoy, añade la fecha, aunque la ventana siga abierta sin volver a leer. Un fallo no cambia ninguna de las dos.
- Indica que la referencia se pierde al cerrar la ventana y que tomar una nueva la sustituye.
- La demo avisa de que sus datos son ficticios y dice qué leería la aplicación en un equipo real.

Las horas salen del reloj del equipo, solo se muestran y no se guardan. Quedan fuera guardar la referencia entre sesiones, que es F05, y añadir otras fuentes, que es F04.

**Prueba de aceptación** · Con un reloj simulado, la referencia es de las 10:32 y otra lectura de las 10:40. Si falla la siguiente, el mensaje dice que el resultado es de las 10:40 y las dos horas se conservan. Al pasar la medianoche aparece la fecha. Una referencia nueva actualiza ambas.

## Para futuras propuestas

Añadir una ficha cuando se vaya a priorizar la idea. Indicar la pregunta del usuario, el alcance por sistema, las exclusiones, los datos que se manejan y una prueba con datos ficticios. Usar el identificador de la ficha en las issues relacionadas.
