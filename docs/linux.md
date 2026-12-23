# Lector de Linux · Autoinicio XDG

[Contrato del prototipo](../README.md) · [Arquitectura](0001-arquitectura.md) · [Funcionalidades](funcionalidades.md)

Qué entradas incluye el inventario `linux-xdg`, cuáles omite y qué no se puede deducir de él. El código está en `crates/noctiris-core/src/linux.rs`.

## Qué directorio se lee

`$XDG_CONFIG_HOME/autostart` si la variable contiene una ruta absoluta. Si falta, está vacía o es relativa, `$HOME/.config/autostart`. Si `HOME` tampoco contiene una ruta absoluta, la lectura falla. No se recorren subdirectorios.

## Qué ocurre con cada archivo

| Caso | Resultado |
| --- | --- |
| Archivo regular `.desktop` de hasta 256 KiB (262 144 bytes), ese tamaño incluido | Figura en el inventario. |
| Archivo `.desktop` de 256 KiB más un byte o mayor | Se omite y suma uno a `skipped`. |
| Nombre no UTF-8 con extensión `.desktop` | Se omite y suma uno a `skipped`. |
| Enlace simbólico `.desktop`, aunque su destino exista | Se omite sin abrirlo y suma uno a `skipped`. |
| Directorio, tubería u otra entrada no regular con extensión `.desktop` | Se omite y suma uno a `skipped`. |
| Cualquier nombre sin extensión `.desktop` | Queda fuera del alcance. No se cuenta. |

La extensión distingue mayúsculas: `Faro.DESKTOP` queda fuera del alcance. El contador indica cuántas entradas se omitieron, no cuáles ni por qué.

## Lectura vacía, parcial y fallida

- **Vacía.** Si el directorio no existe o no contiene archivos `.desktop`, la captura es válida y no tiene entradas.
- **Parcial.** Si `skipped` es mayor que cero, falta información. El panel no da por retirada una entrada que falta: la muestra como ausencia por confirmar. Si los omitió la referencia, las entradas que aparecen quedan como altas por confirmar. La ficha F03 de [funcionalidades](funcionalidades.md) describe cada caso.
- **Fallida.** Se descarta la captura completa y se devuelve un error en cualquiera de estos casos:
  - Ni `XDG_CONFIG_HOME` ni `HOME` contienen una ruta absoluta.
  - El directorio de autoinicio no se puede consultar o listar, por ejemplo por permisos.
  - El directorio de autoinicio es un enlace simbólico o no es un directorio.
  - Hay más de 1024 candidatos `.desktop`, contando los omitidos.
  - Falla la lectura de alguno de los archivos, por ejemplo por permisos.

## Archivos desactivados

Estar en el inventario significa que el archivo existe y se ha podido leer. No significa que se ejecute al iniciar sesión. Noctiris no interpreta el contenido, así que tampoco indica si una entrada está activa.

Según la [especificación XDG Autostart](https://specifications.freedesktop.org/autostart/latest/), un archivo presente puede no iniciarse por varios motivos:

- `Hidden=true` obliga al escritorio a ignorarlo.
- `OnlyShowIn` y `NotShowIn` lo limitan a determinados escritorios.
- `TryExec` lo descarta si el programa indicado no está instalado.

Consecuencias al comparar dentro de una sesión:

- Añadir `Hidden=true` a un archivo que ya existía aparece como **modificación**, no como retirada.
- Un archivo nuevo con `Hidden=true` aparece como **alta**, aunque su efecto puede ser el contrario: si tiene el mismo nombre que una entrada global, la desactiva para ese usuario.
- Cualquier cambio de bytes cuenta como modificación, incluidos comentarios y espacios.
- `Faro.desktop` y `faro.desktop` son entradas distintas. Un cambio en una no afecta a la otra.

## Enlaces

No se sigue ningún enlace simbólico dentro del directorio de autoinicio. Tampoco se admite que el propio `autostart` sea un enlace simbólico. Quien gestione su configuración con enlaces simbólicos verá esas entradas como omitidas o, si el enlace es el directorio, un error de lectura.

Un enlace físico `.desktop` es un archivo regular a todos los efectos: se lee y figura en el inventario, aunque el mismo contenido tenga otro nombre fuera del directorio.

Los directorios superiores sí pueden ser enlaces simbólicos. La configuración base del usuario se considera de confianza y no hay protección frente a otro proceso local que sustituya directorios durante la lectura.

## Qué no cubre

- Entradas globales de `$XDG_CONFIG_DIRS/autostart`, normalmente `/etc/xdg/autostart`. Tampoco se indica si un archivo del usuario sustituye a una de ellas.
- Servicios y temporizadores de systemd, del usuario o del sistema.
- Órdenes de inicio propias del escritorio o del compositor, archivos de inicio de la shell y tareas de cron.
- El autoinicio de medios extraíbles que describe la misma especificación.

## Cómo comprobarlo

```sh
cargo test --locked -p noctiris-core
```

Las pruebas crean archivos ficticios en directorios temporales. No leen `~/.config` ni ejecutan entradas.

| Caso | Prueba |
| --- | --- |
| 256 KiB exactos y un byte más | `admits_exactly_the_size_limit_and_skips_one_more_byte` |
| Nombres no UTF-8 y contador | `skips_and_counts_non_utf8_desktop_names` |
| `Hidden=true` figura sin estado de ejecución | `hidden_entries_are_listed_without_claiming_they_run` |
| Cambio de contenido y mayúsculas | `a_change_only_affects_the_entry_with_the_same_case` |
| Directorios y tuberías con extensión `.desktop` | `skips_and_counts_directories_and_pipes` |
| Máximo de 1024 candidatos | `accepts_the_candidate_limit_and_rejects_one_more` |
| Enlaces simbólicos, archivos retirados y otras extensiones | `tracks_files_and_never_opens_links` |
| Directorio ausente, no válido o enlazado | `missing_directory_is_empty_but_invalid_path_is_an_error` |
| Resolución de la ruta XDG | `xdg_paths` |

La prueba de nombres no UTF-8 necesita un sistema de archivos que los admita, como ext4, Btrfs o tmpfs.

La comprobación con la aplicación abierta lee el perfil real, así que la hace cada responsable en su equipo dentro de la [tarea V1](https://github.com/Lorudarku/noctiris/issues/4). Al anotar el resultado, indicad el escritorio o compositor y evitad nombres de entradas y rutas.
