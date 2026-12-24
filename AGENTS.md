# Instrucciones de trabajo para Noctiris

Lee README.md y PLAN.md. Antes de editar, identifica el ticket, los archivos previstos, los límites del cambio y una prueba de aceptación. Trabaja sobre una rama por tarea. No sobrescribas cambios ajenos ni modifiques tareas de otro agente.

- El producto es un inventario defensivo local de solo lectura para Windows y Linux. No ejecutes entradas detectadas. No actives servicios, telemetría ni actualizaciones automáticas.
- En desarrollo usa fixtures ficticias y directorios temporales. No leas el registro o el perfil real del usuario para depurar sin autorización. No pegues datos del equipo en incidencias, prompts, pruebas o registros.
- Los lectores pertenecen a crates/noctiris-core/src. Usa cfg por sistema y dependencias específicas de cada destino. El núcleo no depende de la interfaz. Tauri solo expone comandos acotados, sin rutas ni comandos arbitrarios.
- Respeta el contrato descrito en README.md. Si la tarea requiere cambiarlo, documenta primero la propuesta y coordínala con ambos responsables. Distingue lectura fallida, vacía y parcial. No etiquetes un cambio como malware.
- Usa textContent para texto externo. Trata nombres de archivo y valores del registro como entradas no fiables.
- Comprueba si hay dependencias nuevas, permisos adicionales o cambios en flujos de CI. Indícalos explícitamente en la revisión y explica su necesidad.
- Ejecuta las pruebas pertinentes. Para JavaScript usa node --test tests/compare.test.cjs tests/ui.test.cjs. Para Rust usa cargo test -p noctiris-core y cargo build -p noctiris. Usa cargo fmt --all sobre cambios de Rust y revisa el diff para evitar cambios ajenos.
- Para revisar una pull request, usa un agente nuevo que no haya participado en el cambio ni conozca las explicaciones de quien lo hizo. Dale la issue, este archivo y el código de la rama en una copia aparte. No puede modificar el repositorio ni publicar nada. Quien pide la revisión comprueba cada hallazgo antes de comunicarlo. Esta revisión no sustituye la de la otra persona responsable.
- Entrega un resumen que incluya archivos modificados, pruebas ejecutadas con resultados, pruebas pendientes y limitaciones por sistema. Nunca declares verificado un sistema que solo se ha simulado. No publiques versiones ni fusiones ramas por tu cuenta.
