# Primer ciclo · Dos personas, dos ramas

## Primera sesión conjunta

1. El nombre acordado es Noctiris y la licencia, GPL-3.0-or-later. Elegid una organización con ambos como responsables.
2. Partid del mismo commit. Uno genera Cargo.lock en la raíz y lo incluye en Git tras revisar las dependencias. El otro actualiza su copia antes de abrir ramas.
3. Ejecutad la demo, las pruebas y la aplicación nativa. Si falla la compilación, anotad el primer error, el SO y la versión de Rust. Eliminad nombres de usuario y rutas privadas del informe.
4. Acordad qué significa «cambio». La versión actual compara bytes de configuración, incluso comentarios en Linux. Una modificación puede ser legítima.
5. Cada uno entrega al modelo el texto de su issue. Si vuestra herramienta no lee AGENTS.md automáticamente, añadidlo al contexto. No uséis la misma carpeta de trabajo para dos tareas simultáneas.

## Tareas del ciclo

El alcance, los criterios de aceptación y el estado de cada tarea se consultan en su issue.

| Tarea | Responsable | Depende de | Revisión |
| --- | --- | --- | --- |
| [B0 · Base común](https://github.com/Lorudarku/noctiris/issues/1) | Dani | — | Ambos confirman el commit de partida. |
| [W1 · Windows y errores de lectura](https://github.com/Lorudarku/noctiris/issues/2) | Dani | B0 | El compañero verifica que los fallos no se convierten en bajas del inventario y que el adaptador no pide escritura. Dani prueba el binario en Windows. |
| [L1 · Arch y límites de XDG](https://github.com/Lorudarku/noctiris/issues/3) | Compañero | B0 | Dani revisa los límites, el uso de enlaces y la privacidad. El compañero prueba el binario en Arch y anota el entorno de escritorio o compositor sin datos personales. |
| [V1 · Validación en ambos sistemas](https://github.com/Lorudarku/noctiris/issues/4) | Ambos | W1 y L1 | Los dos contrastan los resultados sobre el mismo commit. |

## Revisión conjunta de cada pull request

- ¿Podemos explicar el cambio línea a línea y reproducir un fallo que evita?
- ¿Sigue funcionando en ambos sistemas? Revisad los tres destinos de CI y la prueba manual que corresponda.
- ¿Qué permisos se solicitan y qué información cruza el límite entre Rust y la interfaz?
- ¿Podría una configuración legítima parecer una amenaza o una eliminación?
- Revisad dependencias, licencias y alcance del cambio. Haced una revisión humana cruzada antes de integrar.

## Siguiente decisión de arquitectura

Tras validar W1 y L1, diseñad juntos la referencia persistente opcional. Al cerrar Noctiris se pierde el historial. No persistáis las etiquetas de sesión actuales. Acordad qué datos mínimos conservar, cómo borrar la referencia y cómo tratar entradas omitidas sin generar falsas alarmas. Escribid una decisión breve en docs/ antes de pedir código.

Después probadlo con tres personas. Pedidles que identifiquen qué cambió y por qué les importaría abrir Noctiris al día siguiente. Decidid si merece la pena desarrollar avisos, fuentes adicionales o explicaciones locales a partir de sus respuestas.
