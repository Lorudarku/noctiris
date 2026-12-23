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

**Prueba de aceptación** · En la demo, simular cambios muestra una alta, una modificación y una retirada. «Solo cambios» presenta tres filas. Al reiniciar la demo vuelven los datos de partida. En una fuente completa sin variaciones, dos lecturas dan cero cambios.

**Limitación conocida** · En el prototipo una entrada omitida que antes se podía leer puede contar como retirada. El aviso actual informa del riesgo. F03 propone corregir esa ambigüedad.

## F03 · Interpretar lecturas incompletas · Propuesta 0.3

**Pregunta** · ¿Ha desaparecido una entrada o ha dejado de ser legible?

Ejemplo ficticio. La referencia incluye Faro.desktop. La lectura siguiente omite un archivo y deja de mostrar Faro.desktop. Con el contador actual no se puede atribuir la omisión a un archivo concreto.

| Situación | Resultado esperado |
| --- | --- |
| Referencia y captura completas, falta Faro | Retirada confirmada respecto a la referencia. |
| La captura omite archivos y falta Faro | Ausencia por confirmar, excluida del total de retiradas confirmadas. |
| La referencia tenía omisiones y ahora aparece una entrada | Alta por confirmar, excluida del total de altas confirmadas. |
| Fallo de lectura | Se conserva el último resultado válido. |
| Nueva lectura completa con referencia completa | Se recalculan los estados y desaparecen las dudas resueltas. |

**Prueba de aceptación** · Verificar los cinco casos con datos ficticios. La lista, los contadores, el resumen y el filtro coinciden. El estado se entiende sin depender del color.

## F04 · Ampliar el inventario · Propuesta 0.4

**Pregunta** · ¿Qué está ejecutándose y qué está instalado?

Presentar dos listados con origen y cobertura por plataforma. Un proceso activo no implica una instalación registrada. Una aplicación instalada puede estar cerrada. Excluir argumentos de ejecución y acciones de control.

**Prueba de aceptación** · En un ejemplo con una aplicación instalada y cerrada y otra portátil en ejecución, cada vista muestra únicamente lo observado. Si una fuente falla, la otra conserva su resultado.

## F05 · Recordar una referencia · Propuesta 0.5

**Pregunta** · ¿Qué ha cambiado desde la última vez que abrí Noctiris?

El usuario elige si desea guardar una referencia local, puede ver su fecha y borrarla. Antes de programarlo, documentar la comparación entre sesiones, los datos necesarios y las reglas de borrado. Las etiquetas temporales actuales no sirven para comparar sesiones distintas.

**Prueba de aceptación** · Sin activar la función, al reiniciar se parte de cero. Con la opción activa se recupera una referencia válida. Al borrarla y reabrir, deja de estar disponible. Una referencia incompatible produce una explicación y permite empezar de nuevo.

## Para futuras propuestas

Añadir una ficha cuando se vaya a priorizar la idea. Indicar la pregunta del usuario, el alcance por sistema, las exclusiones, los datos que se manejan y una prueba con datos ficticios. Usar el identificador de la ficha en las issues relacionadas.
