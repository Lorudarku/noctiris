# Noctiris 0.2 · Prototipo para Windows y Linux

¿Qué entradas de inicio de sesión han cambiado desde que abrí la aplicación? Noctiris compara configuraciones locales de usuario. No ejecuta entradas, no modifica el inicio y no clasifica software como malicioso. La referencia desaparece al cerrar la aplicación.

[Hoja de ruta](ROADMAP.md) · [Funcionalidades](docs/funcionalidades.md)

## Probar la demo

Extraed toda la carpeta y abrid `ui/index.html`. Pulsad **Simular cambios** y **Solo cambios**. Deben aparecer una alta, una modificación y una retirada. Pulsad después **Simular archivo omitido**: la retirada y otra entrada que falta pasan a «Ausencia por confirmar». Reiniciad la demo para recuperar los datos de muestra. No hace falta instalar nada.

## Desarrollo

Se necesita Rust estable con Cargo. Las pruebas de interfaz utilizan Node.js 24 sin paquetes de npm. Las dependencias se descargan en la primera compilación. Para probar únicamente el núcleo ejecutad `cargo test -p noctiris-core` desde la raíz. El núcleo no necesita WebKit ni WebView2.

### Windows

Seguid los [requisitos de Tauri](https://v2.tauri.app/start/prerequisites/#windows). Instalad Microsoft C++ Build Tools con la carga de trabajo de escritorio con C++, el SDK de Windows, WebView2 y la cadena estable MSVC de Rust. Reiniciad la terminal y verificad `rustc -Vv` y `cargo -V`.

### Arch Linux

Usad un escritorio gráfico y el entorno de Rust que ya tengáis. Si no tenéis Rust, podéis instalar el paquete rust de Arch o seguir [rustup](https://rustup.rs/). No hace falta instalar ambos. En un sistema actualizado, los paquetes gráficos y de compilación se pueden instalar así:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 curl wget file openssl appmenu-gtk-module libappindicator librsvg xdotool
```

Consultad [Tauri en Linux](https://v2.tauri.app/start/prerequisites/#linux) y [libappindicator en Arch](https://archlinux.org/packages/extra/x86_64/libappindicator/) para los nombres actuales. Ejecutad el desarrollo y la app con la cuenta normal. La CI usa Arch en un contenedor que compila sin abrir una ventana. Comprobad manualmente el funcionamiento con vuestro escritorio real.

### Comandos comunes

Desde la carpeta con Cargo.toml, en PowerShell o en Bash:

```sh
node --test tests/compare.test.cjs tests/ui.test.cjs
cargo test -p noctiris-core
cargo build -p noctiris
cargo run -p noctiris
```

Cargo.lock está en el repositorio para que todos compiléis las mismas versiones. La CI usa `--locked` y falla si Cargo.toml cambia sin actualizar ese archivo. Si añadís o actualizáis una dependencia, incluid el Cargo.lock resultante en el mismo commit.

Comprobad el distintivo **Windows · Run** o **Linux · XDG**. Si veis Demo, la interfaz no está conectada a Rust. Pulsad **Volver a leer** sin cambiar nada y comprobad que los contadores de cambios siguen en cero cuando la fuente no cambia. Un listado vacío puede ser correcto. Para los casos de prueba de cambio, usad la demo y las pruebas con datos temporales.

## Arquitectura

| Componente | Responsabilidad |
| --- | --- |
| crates/noctiris-core/src/lib.rs | Contrato Rust, sesión y etiquetas temporales |
| crates/noctiris-core/src/windows.rs | Lectura del registro de usuario |
| crates/noctiris-core/src/linux.rs | Inventario XDG de usuario |
| src-tauri/ | Ventana y operación snapshot |
| ui/ | Presentación y comparación, con demo local |
| tests/ | Comparador y DOM simulado |
| .github/workflows/check.yml | Pruebas JavaScript y compilación en Windows, Ubuntu y Arch |

### Contrato y límites de la versión

La operación `snapshot` no recibe argumentos. Ejemplo sintético de respuesta:

```json
{"source":"linux-xdg","entries":[{"name":"Faro.desktop","revision":"0000000000000001"}],"skipped":1,"omitted":[{"name":"Enlace.desktop","reason":"link"}]}
```

`omitted` indica qué archivos se han omitido y por qué, y `skipped` es siempre su número. El panel todavía no muestra los nombres ni los motivos, solo cuántos son.

- **windows-run** lee los valores con nombre de `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`. Omite el valor predeterminado sin nombre. No cubre otras claves, servicios, tareas ni el estado de habilitación. `omitted` siempre está vacío. El comparador usa minúsculas JavaScript, una aproximación para Windows que puede diferir en nombres Unicode. [Referencia de Microsoft](https://learn.microsoft.com/windows/win32/setupapi/run-and-runonce-registry-keys).
- **linux-xdg** examina archivos regulares .desktop en `$XDG_CONFIG_HOME/autostart`, con `~/.config/autostart` como alternativa si la variable falta, está vacía o es relativa. Compara los bytes completos y distingue mayúsculas. Omite los enlaces de archivo, entradas no regulares, nombres no UTF-8, archivos sin permiso de lectura y archivos de más de 256 KiB. Los [motivos](docs/linux.md#qué-se-sabe-de-un-archivo-omitido) están documentados. Rechaza directorios de autoinicio enlazados y más de 1024 candidatos. No interpreta Hidden, OnlyShowIn ni Exec. Quedan fuera las entradas globales, systemd y configuraciones específicas del escritorio. [XDG Autostart](https://specifications.freedesktop.org/autostart/latest/) y [directorios XDG](https://specifications.freedesktop.org/basedir/latest/).
- Si falta la fuente se devuelve una lista vacía. Un error de lectura descarta la captura y conserva la anterior. Si una lectura omite archivos, las entradas que faltan figuran como ausencias por confirmar. Si los omitió la referencia, las que aparecen figuran como altas por confirmar. Ninguna cuenta como alta o retirada confirmada. Los nombres pueden contener información personal, así que usad la demo en capturas públicas.
- La etiqueta revision incluye el tipo y contenido y solo tiene sentido en la misma sesión. Puede haber colisiones. No es una prueba de integridad. La interfaz no recibe el contenido de los archivos ni los argumentos de los programas.
- No se incluyen telemetría propia, IA en ejecución ni almacenamiento de inventarios. La compilación, las dependencias y las herramientas de desarrollo son externas a esta garantía de alcance del prototipo.

## Empezar juntos

Revisad PLAN.md para la primera sesión y los enlaces a las tareas del ciclo, AGENTS.md para las reglas de trabajo y docs/0001-arquitectura.md para los compromisos de diseño.

Para empezar en otro equipo:

```sh
git clone https://github.com/Lorudarku/noctiris.git
cd noctiris
git switch -c feat/nombre-de-la-tarea
```

El proyecto se llamó Vigía hasta diciembre de 2026. Si ya teníais una copia, actualizad su dirección con `git remote set-url origin https://github.com/Lorudarku/noctiris.git`.

Cada uno trabaja en una rama propia y abre una pull request que revisa el otro.

## Licencia

Copyright © 2026 Los autores de Noctiris. Son las personas que figuran en el historial de este repositorio.

Noctiris es software libre. Podéis usarlo, estudiarlo, modificarlo y redistribuirlo según los términos de la Licencia Pública General de GNU (GPL), en su versión 3 o, a vuestra elección, en cualquier versión posterior. Quien distribuya una versión modificada debe ofrecer su código fuente con la misma licencia. Se distribuye sin ninguna garantía. El texto completo está en [LICENSE](LICENSE) y el identificador SPDX es `GPL-3.0-or-later`.

El código publicado antes de este cambio se ofreció con Apache-2.0 y se puede seguir usando con esa licencia.
