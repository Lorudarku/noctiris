# Ciclo 0.3 · Entender los cambios

La [hoja de ruta](ROADMAP.md) explica el objetivo de cada versión y el [catálogo funcional](docs/funcionalidades.md), lo que podrá comprobar una persona. Este documento recoge las tareas del ciclo, su orden y cómo se revisan.

## Tareas del ciclo

El alcance, los criterios de aceptación y el estado de cada tarea se consultan en su issue. Se hacen en este orden.

| Tarea | Responsable | Depende de | Revisión |
| --- | --- | --- | --- |
| [I1 · Cambios confirmados y dudosos](https://github.com/Lorudarku/noctiris/issues/12) | Lorudarku | [V1](https://github.com/Lorudarku/noctiris/issues/4) | Dani comprueba la tabla de estados y recorre la demo. |
| [I2 · Origen y duración de la referencia](https://github.com/Lorudarku/noctiris/issues/13) | Lorudarku | I1 | Dani lee los textos y prueba las horas en Windows. |
| [U1 · Prueba con tres personas](https://github.com/Lorudarku/noctiris/issues/14) | Ambos | I1 e I2 | Los dos acuerdan el guion y revisan las respuestas. |
| [V2 · Validación en ambos sistemas](https://github.com/Lorudarku/noctiris/issues/15) | Ambos | I1, I2 y U1 | Los dos contrastan los resultados sobre el mismo commit. |

La tarea [L2 · Archivos omitidos en Linux](https://github.com/Lorudarku/noctiris/issues/16) cambia el contrato y no bloquea la 0.3. Se fusiona después de I1 y cuando los dos acepten el campo nuevo.

Las tareas del ciclo anterior fueron [B0](https://github.com/Lorudarku/noctiris/issues/1), [W1](https://github.com/Lorudarku/noctiris/issues/2), [L1](https://github.com/Lorudarku/noctiris/issues/3) y [V1](https://github.com/Lorudarku/noctiris/issues/4).

## Cómo trabajamos

- Cada tarea tiene su issue, su rama y su pull request. No uséis la misma carpeta de trabajo para dos tareas simultáneas.
- Entregad al modelo el texto de la issue. Si vuestra herramienta no lee AGENTS.md automáticamente, añadidlo al contexto.
- Si falla la compilación, anotad el primer error, el SO y la versión de Rust. Eliminad nombres de usuario y rutas privadas del informe.
- «Cambio» significa que han cambiado los bytes de la configuración, incluso los comentarios en Linux. Una modificación puede ser legítima.

## Revisión conjunta de cada pull request

- ¿Podemos explicar el cambio línea a línea y reproducir un fallo que evita?
- ¿Sigue funcionando en ambos sistemas? Revisad los tres destinos de CI y la prueba manual que corresponda.
- ¿Qué permisos se solicitan y qué información cruza el límite entre Rust y la interfaz?
- ¿Podría una configuración legítima parecer una amenaza o una eliminación?
- Revisad dependencias, licencias y alcance del cambio. Haced una revisión humana cruzada antes de integrar.

## Decisiones pendientes

- **Siguiente versión.** Tras la prueba con tres personas, decidid si la 0.4 sigue como está o se adelanta la referencia guardada, que es F05. Anotad la decisión en ROADMAP.md.
- **Referencia guardada.** Al cerrar Noctiris se pierde el historial. No persistáis las etiquetas de sesión actuales. Antes de pedir código, acordad qué datos mínimos conservar, cómo borrar la referencia y cómo tratar las entradas omitidas sin generar falsas alarmas. Escribid una decisión breve en docs/.
- **Organización en GitHub.** Decidid si el repositorio pasa a una organización con ambos como responsables.
