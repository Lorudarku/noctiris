# Lector de Windows

[Contrato del prototipo](../README.md#contrato-y-límites-de-la-versión) · [Funcionalidades](funcionalidades.md) · [Código](../crates/noctiris-core/src/windows.rs)

Noctiris lee los valores con nombre de `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`. Abre la clave solo con permiso de consulta (`KEY_QUERY_VALUE`). No la crea, no la modifica y no ejecuta las entradas.

## Cómo se interpreta cada resultado

| Situación | Resultado | Qué muestra el panel |
| --- | --- | --- |
| La clave no existe | Captura vacía válida | Listado vacío, sin error |
| La clave existe y no tiene valores con nombre | Captura vacía válida | Listado vacío, sin error |
| Acceso denegado u otro fallo al abrir la clave | Error | Aviso de error. Conserva el último resultado válido, si lo hay |
| Valor predeterminado, sin nombre | Se ignora y no cuenta como omitido | Nada |
| Fallo al leer un valor, aunque otros ya se hayan leído | Error. Se descarta toda la captura | Aviso de error. Conserva el último resultado válido, si lo hay |

Una captura parcial haría pasar por retiradas las entradas que faltan. Por eso el primer fallo descarta lo leído. El código de «no encontrado» solo significa fuente vacía al abrir la clave. Si aparece al leer un valor, es un error.

## Qué datos salen del lector

Cada entrada contiene el nombre del valor y una etiqueta `revision` que solo sirve durante la sesión. El comando se usa para calcular esa etiqueta y no se incluye en la captura. Los errores del lector contienen un código de Windows, sin nombres ni comandos. La aplicación los sustituye por un mensaje fijo antes de pasarlos a la interfaz.

El nombre del valor sí se muestra y puede contener información personal. Usad la demo en las capturas públicas.

## Reproducir cada caso

Las pruebas simulan la apertura de la clave y sus valores con datos ficticios. No abren el registro. Desde la raíz del repositorio, en Windows:

```sh
cargo test --locked -p noctiris-core
```

Para ejecutar un solo caso, añadid el nombre de la prueba al final del comando.

| Caso | Prueba |
| --- | --- |
| Clave ausente | `missing_key_is_a_valid_empty_capture` |
| Acceso denegado y otros fallos de apertura | `other_open_failures_are_errors` |
| Valor sin nombre | `unnamed_value_is_ignored` |
| Fallo después de un valor válido | `failure_after_a_valid_value_discards_the_capture` |
| Comandos fuera de la captura y de los errores | `commands_never_reach_the_snapshot_or_the_errors` |

La prueba `read_current_user` lee el registro real y está desactivada por defecto. La CI la ejecuta en una máquina temporal. En un equipo propio, lanzadla solo con autorización de su usuario:

```sh
cargo test --locked -p noctiris-core read_current_user -- --ignored
```

## Validación manual

Esta comprobación lee las entradas reales del usuario y se coordina en la [tarea V1](https://github.com/Lorudarku/noctiris/issues/4). No hace falta modificar el registro.

1. Ejecutad `cargo run -p noctiris` y comprobad el distintivo **Windows · Run**.
2. Pulsad **Volver a leer** sin cambiar nada. Los contadores de cambios deben seguir en cero.
3. Comprobad que el panel muestra nombres y estados, sin rutas ni argumentos.

Los casos de error se verifican con las pruebas sintéticas. No cambiéis los permisos de la clave para provocarlos.

## Limitaciones

- Un nombre con Unicode no válido o un valor de un tipo que la biblioteca `winreg` no reconoce produce un error. Mientras exista, la lectura completa falla. En Linux, un nombre no UTF-8 se cuenta como omitido y el resto se lee.
- La clave puede cambiar durante la lectura. La captura no es una imagen instantánea del registro. Si otro programa borra un valor en ese momento, otra entrada puede quedar fuera sin que haya error y aparecer como retirada hasta la siguiente lectura.
- No se consultan otras claves de inicio, servicios, tareas programadas ni si la entrada está deshabilitada en Windows.
