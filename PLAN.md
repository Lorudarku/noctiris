# Primer ciclo · Dos personas, dos ramas

## Primera sesión conjunta

1. Acordad nombre y licencia antes de publicar. El borrador usa Apache-2.0. Elegid una organización con ambos como responsables.
2. Partid del mismo commit. Uno genera Cargo.lock en la raíz y lo incluye en Git tras revisar las dependencias. El otro actualiza su copia antes de abrir ramas.
3. Ejecutad la demo, las pruebas y la aplicación nativa. Si falla la compilación, anotad el primer error, el SO y la versión de Rust. Eliminad nombres de usuario y rutas privadas del informe.
4. Acordad qué significa «cambio». La versión actual compara bytes de configuración, incluso comentarios en Linux. Una modificación puede ser legítima.
5. Cada uno entrega al modelo el ticket de su rama. Si vuestra herramienta no lee AGENTS.md automáticamente, añadidlo al contexto. No uséis la misma carpeta de trabajo para dos tareas simultáneas.

## Ticket W1 · Dani · Windows y errores de lectura

Rama sugerida `feat/windows-resultados`. Prompt para el modelo:

> Lee AGENTS.md y el contrato de README.md. Trabaja en crates/vigia-core/src/windows.rs y docs/windows.md. Separa el tratamiento de los resultados de apertura y enumeración en funciones comprobables con datos sintéticos. Cubre clave ausente, acceso denegado, valor sin nombre y fallo tras una lectura válida. Los fallos deben descartar la captura parcial y nunca mostrar comandos. No leas ni modifiques el registro real. Conserva el contrato y el adaptador Linux. Documenta cómo validar el resultado manualmente en Windows. Indica qué pruebas has podido ejecutar.

La revisión corresponde al compañero. Verificar que los fallos no se convierten en bajas del inventario y que el adaptador no pide escritura. Dani prueba el binario en Windows.

## Ticket L1 · Compañero · Arch y límites de XDG

Rama sugerida `feat/linux-cobertura`. Prompt para el modelo:

> Lee AGENTS.md y el contrato de README.md. Trabaja en crates/vigia-core/src/linux.rs y docs/linux.md. Amplía las pruebas con directorios temporales para archivos de exactamente 256 KiB y un byte más, nombres no UTF-8 y un archivo marcado Hidden=true. Comprueba los contadores de omitidos y que la referencia detecta cambios de contenido. Documenta qué implica inventariar un archivo desactivado y qué no cubre XDG. No invoques Exec, no consultes el HOME real ni cambies el contrato o el adaptador de Windows. Informa de los resultados.

Dani revisa los límites, el uso de enlaces y la privacidad. El compañero prueba el binario en Arch y anota el entorno de escritorio o compositor sin datos personales.

## Revisión conjunta de cada pull request

- ¿Podemos explicar el cambio línea a línea y reproducir un fallo que evita?
- ¿Sigue funcionando en ambos sistemas? Revisad los tres destinos de CI y la prueba manual que corresponda.
- ¿Qué permisos se solicitan y qué información cruza el límite entre Rust y la interfaz?
- ¿Podría una configuración legítima parecer una amenaza o una eliminación?
- Revisad dependencias, licencias y alcance del cambio. Haced una revisión humana cruzada antes de integrar.

## Siguiente decisión de arquitectura

Tras validar W1 y L1, diseñad juntos la referencia persistente opcional. Al cerrar Vigía se pierde el historial. No persistáis las etiquetas de sesión actuales. Acordad qué datos mínimos conservar, cómo borrar la referencia y cómo tratar entradas omitidas sin generar falsas alarmas. Escribid una decisión breve en docs/ antes de pedir código.

Después probadlo con tres personas. Pedidles que identifiquen qué cambió y por qué les importaría abrir Vigía al día siguiente. Decidid si merece la pena desarrollar avisos, fuentes adicionales o explicaciones locales a partir de sus respuestas.
