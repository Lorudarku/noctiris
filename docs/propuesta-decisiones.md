# Propuesta · Decisiones de la 0.4 a la 1.0

La [hoja de ruta](../ROADMAP.md) fija el objetivo de cada versión, pero todas a partir de la 0.4 tienen una decisión previa sin tomar. Esta propuesta crea una tarea por versión para tomarla. Cada tarea termina con una decisión escrita, no con código. Las tareas de programación de una versión se crean cuando su decisión está cerrada.

| Tarea | Versión | Prepara | Cuándo se empieza |
| --- | --- | --- | --- |
| D1 · Referencia guardada | 0.5 | Angel | Ya |
| D2 · Procesos y software | 0.4 | Dani y Angel | Al cerrar la 0.3 |
| D3 · Conexiones activas | 0.6 | Angel | Al cerrar la versión anterior |
| D4 · Indicadores de seguridad | 0.7 | Dani | Al cerrar la versión anterior |
| D5 · Ajustes de privacidad | 0.8 | Dani y Angel | Al cerrar la versión anterior |
| D6 · IA local | 0.9 | Dani | En cualquier momento, no bloquea la 1.0 |
| D7 · Versión 1.0 | 1.0 | Dani y Angel | Al cerrar la 0.8 |

El reparto y el orden son una propuesta.

## Hitos

El repositorio no tiene ninguno. Quedarían así:

| Hito | Issues |
| --- | --- |
| v0.3 | [#12](https://github.com/Lorudarku/noctiris/issues/12) y [#13](https://github.com/Lorudarku/noctiris/issues/13) (cerradas), [#14](https://github.com/Lorudarku/noctiris/issues/14), [#15](https://github.com/Lorudarku/noctiris/issues/15), [#21](https://github.com/Lorudarku/noctiris/issues/21) |
| v0.4 | D2, [#16](https://github.com/Lorudarku/noctiris/issues/16), [#23](https://github.com/Lorudarku/noctiris/issues/23) |
| v0.5 | D1 |
| v0.6 | D3 |
| v0.7 | D4 |
| v0.8 | D5 |
| v0.9 | D6 |
| v1.0 | D7, [#10](https://github.com/Lorudarku/noctiris/issues/10) |

[#16](https://github.com/Lorudarku/noctiris/issues/16) y [#23](https://github.com/Lorudarku/noctiris/issues/23) van a la v0.4 porque no bloquean la 0.3.

## Texto de cada tarea

Lo que sigue es el título y el texto con el que se crearía cada issue.

---

# [D1] Acordar cómo se guarda y se borra una referencia local

**Noctiris v0.5 · Ficha [F05](https://github.com/Lorudarku/noctiris/blob/main/docs/funcionalidades.md) · Se puede empezar ya, no depende de #14**

## Resultado esperado

Los dos hemos acordado si Noctiris podrá guardar una referencia entre sesiones, qué guarda y cómo se borra. La decisión queda en `docs/0002-referencia-local.md`. En esta tarea no se programa nada.

## Alcance

Punto de partida:

- La referencia se pierde al cerrar la ventana. Guardarla sería la primera vez que Noctiris escribe un inventario en el disco.
- La etiqueta `revision` no sirve para comparar dos sesiones, porque se calcula con una clave aleatoria que cambia en cada arranque.
- `snapshot` no recibe argumentos. Guardar y borrar necesitarían operaciones nuevas, y eso cambia el contrato.
- Tauri coloca por defecto los datos de cada aplicación en una carpeta con el nombre de su `identifier`, que ahora es `local.noctiris.desktop`. Si cambia más adelante, la aplicación no encontraría la referencia guardada.

Preguntas que hay que contestar:

1. ¿Se guarda la referencia o seguimos solo con la sesión?
2. ¿Qué se guarda de cada entrada? Tiene que bastar para saber si ha cambiado, sin guardar el comando ni permitir deducirlo. Los nombres también dicen qué programas usa la persona.
3. ¿En qué carpeta y con qué permisos? ¿Es definitivo el `identifier`?
4. ¿Cuánto tiempo se conserva y cómo se borra? ¿Qué pasa con ella al desinstalar?
5. ¿Qué hace el panel si la referencia es de otra versión, está dañada o se tomó con archivos sin leer?

Queda fuera programarlo, guardar un historial con varias referencias, sincronizarla entre equipos y añadir una base de datos.

## Criterios de aceptación

- [ ] El documento contesta las cinco preguntas y dice si se acepta, se aplaza o se descarta, con el motivo.
- [ ] Si se acepta, cumple lo que ya pide F05: solo se guarda si la persona lo elige, se ve la fecha y se puede borrar.
- [ ] Describe tres casos con datos ficticios: recuperar la referencia al volver a abrir, borrarla, y encontrar una incompatible o incompleta.
- [ ] Incluye la propuesta de cambio de contrato.
- [ ] Los dos la aceptan por escrito. Si sale adelante, se crean las tareas de programación en la v0.5.

## Verificación

Seguir los tres casos sobre el papel y comprobar que ninguno da por retirada una entrada que solo no se pudo leer, como pide F03.

## Coordinación

Propuesta: redacta Angel, como en la planificación inicial, y revisa Dani. Rama sugerida: `docs/referencia-local`.

---

# [D2] Decidir qué procesos y qué software instalado se pueden mostrar

**Noctiris v0.4 · Ficha [F04](https://github.com/Lorudarku/noctiris/blob/main/docs/funcionalidades.md) · Se empieza al cerrar la 0.3, salvo que #14 adelante la 0.5**

## Resultado esperado

Sabemos qué procesos y qué software instalado puede mostrar Noctiris en cada sistema con una cuenta normal, y qué queda fuera. F04 lo recoge y las tareas de programación están creadas.

## Alcance

Punto de partida, según la documentación oficial y sin probarlo todavía en un equipo:

| | Windows | Linux |
| --- | --- | --- |
| Procesos | La lista del sistema da el [nombre del ejecutable](https://learn.microsoft.com/windows/win32/api/tlhelp32/ns-tlhelp32-processentry32w). Para la ruta hay que consultar cada proceso, y algunos pueden denegarlo. | Se leen en `/proc`. La [ruta del ejecutable](https://man7.org/linux/man-pages/man5/proc_pid_exe.5.html) necesita permiso sobre el proceso, y la opción [`hidepid`](https://man7.org/linux/man-pages/man5/proc.5.html) puede ocultar los de otros usuarios. |
| Software instalado | La [clave Uninstall](https://learn.microsoft.com/windows/win32/msi/uninstall-registry-key) del registro. Falta comprobar las instalaciones por usuario y las de Microsoft Store. | No hay una lista común. En Arch está la base de datos de pacman. Flatpak y los programas copiados a mano van aparte. |

`noctiris-core` prohíbe el código `unsafe`. Listar procesos en Windows obliga a llamar a funciones del sistema, así que hará falta una dependencia nueva o revisar esa norma.

Preguntas que hay que contestar:

1. ¿Qué se muestra de cada proceso: solo el nombre, o también la ruta y el usuario?
2. ¿Salen todos los procesos o solo los de la cuenta? ¿Cómo se avisa de los que no se han podido leer?
3. ¿Qué cuenta como «instalado» en cada sistema? ¿Cubrimos solo Arch o más distribuciones?
4. ¿Estas listas se comparan con una referencia o solo se consultan? Los procesos cambian continuamente y la comparación podría ser solo ruido.
5. ¿Se amplía `snapshot` o se crea una operación por lista? Si una falla, la otra tiene que conservar su resultado.

Queda fuera, como ya dice F04, mostrar los argumentos de los procesos y ofrecer acciones de control. Tampoco se cierran procesos, se desinstalan programas ni se piden permisos de administrador.

## Criterios de aceptación

- [ ] Una tabla dice, por sistema y por lista, qué se lee, qué no se ve sin permisos de administrador y cómo se avisa.
- [ ] F04 recoge el alcance acordado y los casos de lectura vacía, fallida y parcial.
- [ ] La propuesta de contrato está escrita y aceptada por los dos antes de programar.
- [ ] Si hace falta una dependencia, se anotan su licencia y el motivo.
- [ ] Están creadas las tareas de la v0.4: lector de Windows, lector de Linux, panel y validación.

## Verificación

Cada responsable comprueba los límites en su equipo, con autorización para esa lectura. Se publica solo un resumen, sin nombres de procesos ni de programas.

## Coordinación

Propuesta: Dani prepara la parte de Windows y Angel la de Linux. Los dos revisan el resultado. Rama sugerida: `docs/inventario-0.4`.

---

# [D3] Decidir qué se muestra de las conexiones activas

**Noctiris v0.6 · Se empieza al cerrar la versión anterior · Reutiliza la lista de procesos de la v0.4**

## Resultado esperado

Sabemos qué puede decir Noctiris sobre las aplicaciones que tienen conexiones activas en el propio equipo, y qué hace cuando faltan permisos. Hay una ficha nueva en `docs/funcionalidades.md`.

## Alcance

Punto de partida, según la documentación oficial y sin probarlo todavía en un equipo:

- **Windows** · El sistema da la [lista de conexiones TCP](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable) con el proceso al que pertenece cada una. La documentación no menciona permisos especiales, pero hay que comprobarlo.
- **Linux** · Las conexiones se leen en `/proc/net`. Para saber de qué proceso es cada una hay que [mirar sus archivos abiertos](https://man7.org/linux/man-pages/man5/proc_pid_fd.5.html), y eso necesita permiso sobre el proceso. Con una cuenta normal, muchas conexiones de otros usuarios quedarían sin aplicación conocida.

Preguntas que hay que contestar:

1. ¿Qué se muestra: solo qué aplicaciones tienen conexiones, o también la dirección y el puerto? Las direcciones pueden revelar qué servicios usa la persona.
2. ¿Se incluyen los programas que solo esperan conexiones? ¿Y UDP, que no tiene conexiones como tal?
3. ¿Cómo se presenta una conexión sin aplicación conocida, para que no parezca sospechosa?
4. ¿Se lee solo cuando la persona lo pide? Una conexión corta puede no aparecer nunca, y el panel debería decirlo.

Queda fuera capturar tráfico, bloquear conexiones y guardar un historial. También buscar el nombre de una dirección, porque obligaría a Noctiris a hacer consultas de red.

## Criterios de aceptación

- [ ] Una tabla dice qué datos se leen en cada sistema, para qué hacen falta y qué falta sin permisos de administrador.
- [ ] La ficha nueva incluye pregunta, alcance, exclusiones y una prueba con datos ficticios, con el caso de una conexión sin aplicación conocida.
- [ ] Ningún texto presenta una conexión como peligrosa.
- [ ] La propuesta de contrato y las dependencias nuevas, si las hay, están acordadas por los dos.
- [ ] Si se acepta, están creadas las tareas de la v0.6. Si no, `ROADMAP.md` explica por qué.

## Verificación

Cada responsable prueba en su equipo con un programa de prueba que se conecte a sí mismo en local. No se publican direcciones ni aplicaciones reales.

## Coordinación

Propuesta: redacta Angel y revisa Dani, que comprueba la parte de Windows. Rama sugerida: `docs/conexiones`.

---

# [D4] Elegir los indicadores de seguridad y cómo se explican

**Noctiris v0.7 · Se empieza al cerrar la versión anterior**

## Resultado esperado

Hay una lista corta de indicadores de seguridad que Noctiris puede leer sin permisos de administrador y explicar bien. Hay una ficha nueva en `docs/funcionalidades.md`.

## Alcance

La hoja de ruta no dice qué indicadores son. Estos candidatos sirven para empezar a hablar y hay que comprobarlos:

| Candidato | Windows | Linux |
| --- | --- | --- |
| Antivirus | [Centro de seguridad](https://learn.microsoft.com/windows/win32/api/wscapi/nf-wscapi-wscgetsecurityproviderhealth) | No hay un equivalente común |
| Cortafuegos | Centro de seguridad | Depende del programa que lo gestione, y leer las reglas suele necesitar administrador |
| Arranque seguro | Por comprobar | Por comprobar |

Un ejemplo de por qué hay que explicarlos: si el servicio del Centro de seguridad de Windows está parado, la consulta devuelve siempre «mal» como estado. Solo el código de respuesta permite saber que en realidad no lo ha comprobado.

Preguntas que hay que contestar:

1. ¿Qué indicadores entran en la primera versión? Mejor pocos y bien explicados.
2. ¿De dónde sale cada uno, qué significa y qué no significa?
3. ¿Qué se muestra cuando no se puede saber? Tiene que distinguirse de «desactivado».
4. ¿Qué se hace con un indicador que solo existe en un sistema?

Queda fuera cambiar ajustes, dar una nota global, recomendar productos y decir que un equipo es seguro o que está infectado.

## Criterios de aceptación

- [ ] Cada indicador elegido tiene fuente, significado, limitaciones y al menos una situación ambigua explicada.
- [ ] Cada indicador se ha leído con una cuenta normal en el sistema al que corresponde.
- [ ] La ficha nueva distingue «activado», «desactivado» y «no se puede saber», y no depende del color.
- [ ] Los candidatos descartados figuran con su motivo.
- [ ] Si se acepta, están creadas las tareas de la v0.7. Si no, `ROADMAP.md` explica por qué.

## Verificación

Cada responsable comprueba los indicadores de su sistema, con autorización para esa lectura. No se publica el estado real de ningún equipo.

## Coordinación

Propuesta: redacta Dani y revisa Angel, que comprueba la parte de Linux. Rama sugerida: `docs/indicadores-seguridad`.

---

# [D5] Elegir los ajustes de privacidad de cada sistema

**Noctiris v0.8 · Se empieza al cerrar la versión anterior**

## Resultado esperado

Hay una lista de ajustes de privacidad que Noctiris puede leer en cada sistema, con una explicación de qué controla cada uno. Hay una ficha nueva en `docs/funcionalidades.md`.

## Alcance

Punto de partida, sin probarlo todavía en un equipo:

- **Windows** · Microsoft [documenta valores del registro](https://learn.microsoft.com/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services) para el identificador de publicidad, los datos de diagnóstico, la cámara y el micrófono. Muchos son directivas de empresa y no siempre coinciden con lo que se ve en Configuración.
- **Linux** · Dependen del escritorio. No hay una lista común, y con un compositor sin escritorio completo puede no haber ninguno. Hay que comprobar qué ofrece cada uno.

Preguntas que hay que contestar:

1. ¿Qué ajustes entran? Solo los que se puedan leer con una cuenta normal y explicar en una frase.
2. Si un ajuste se guarda en varios sitios, ¿cuál se muestra?
3. ¿Qué escritorios de Linux se cubren y qué ve quien usa otro?
4. ¿Cómo se explica que un sistema tenga más ajustes que el otro, sin que parezca una comparación entre ellos?

Queda fuera cambiar ajustes, recomendar un valor concreto y revisar los ajustes de navegadores u otras aplicaciones.

## Criterios de aceptación

- [ ] Cada ajuste tiene fuente, qué controla, valores posibles y qué se muestra si no existe.
- [ ] En Windows se ha comprobado que lo leído coincide con lo que muestra Configuración, o se explica la diferencia.
- [ ] En Linux constan los escritorios comprobados. Los demás figuran como no comprobados.
- [ ] La ficha nueva incluye una prueba con datos ficticios.
- [ ] Si se acepta, están creadas las tareas de la v0.8. Si no, `ROADMAP.md` explica por qué.

## Verificación

Cada responsable comprueba los ajustes de su sistema, con autorización para esa lectura. No se publican los valores reales de ningún equipo.

## Coordinación

Propuesta: redacta Angel la parte de Linux y Dani la de Windows. Cada uno revisa la del otro. Rama sugerida: `docs/ajustes-privacidad`.

---

# [D6] Decidir si la IA local aporta algo frente a textos fijos

**Noctiris v0.9 · Experimento · No bloquea la 1.0**

## Resultado esperado

Sabemos si un modelo de IA que funcione en el propio equipo explica los resultados mejor que unos textos fijos, y si compensa lo que ocupa y consume. «No merece la pena» es una respuesta válida.

## Alcance

Se comparan dos formas de explicar los mismos casos ficticios: textos fijos escritos por nosotros y al menos un modelo local. Se prueba fuera de la aplicación, sin añadir nada a Noctiris.

La IA que usamos para programar y una posible IA dentro del producto son decisiones distintas, como recoge `docs/0001-arquitectura.md`.

Preguntas que hay que contestar:

1. ¿Qué tendría que explicar que no se pueda resolver con un texto fijo?
2. ¿Cuánto ocupa el modelo, cuánta memoria usa y cuánto tarda en un equipo normal?
3. ¿Con qué frecuencia se equivoca o llama peligroso a algo que no se puede saber?
4. ¿Cómo llega el modelo al equipo sin descargas automáticas? ¿Permite su licencia distribuirlo o usarlo con Noctiris?
5. Un nombre de archivo podría contener instrucciones para el modelo. ¿Qué pasa en ese caso?

Queda fuera enviar datos a un servicio externo, activar la IA por defecto y usarla para clasificar programas como peligrosos.

## Criterios de aceptación

- [ ] Hay un conjunto de casos ficticios con la respuesta correcta escrita antes de probar. Incluye entradas en duda y un nombre con instrucciones para el modelo.
- [ ] Una tabla compara aciertos, errores graves, tiempo, memoria y tamaño de las dos opciones, con el equipo y el modelo usados.
- [ ] Los dos deciden si se sigue, se aplaza o se descarta, y `ROADMAP.md` recoge el motivo.
- [ ] Si se sigue, hay una ficha nueva: opcional, desactivada por defecto y sin conexión.

## Verificación

El otro responsable repite la prueba con los mismos casos y compara los resultados. Solo se usan datos ficticios.

## Coordinación

Propuesta: prepara la prueba Dani y la repite Angel. Rama sugerida: `docs/explicaciones-ia`.

---

# [D7] Decidir qué incluye la 1.0 y cómo se distribuye

**Noctiris v1.0 · Se empieza al cerrar la 0.8, sin esperar a la 0.9 · Relacionada con #10**

## Resultado esperado

Sabemos qué tiene que cumplir la 1.0 para que una persona pueda instalarla, usarla y desinstalarla sin nuestra ayuda. Las tareas que faltan están creadas.

## Alcance

Punto de partida:

- No hay ninguna versión publicada. La creación de instaladores está desactivada en `src-tauri/tauri.conf.json`.
- Tauri puede crear [instaladores de Windows](https://v2.tauri.app/distribute/windows-installer/) en `.exe` y `.msi`, y [varios formatos de Linux](https://v2.tauri.app/distribute/), entre ellos AppImage, `.deb`, `.rpm`, Flatpak y AUR.
- El instalador de Windows descarga WebView2 si el equipo no lo tiene, salvo que se configure de otra forma. Eso implica una conexión a internet que hay que explicar.
- Windows puede avisar de que no reconoce una aplicación [sin firmar](https://v2.tauri.app/distribute/sign/windows/), y con Control inteligente de aplicaciones puede bloquearla. Firmar puede costar dinero.

Preguntas que hay que contestar:

1. ¿Qué versiones de Windows y qué distribuciones de Linux se soportan? Es decir, dónde probamos cada versión antes de publicarla.
2. ¿Qué formato se publica en cada sistema y quién lo compila: la CI o uno de nosotros?
3. ¿Se firma? Si no, ¿qué se le explica a quien vea el aviso?
4. ¿Qué queda en el equipo al desinstalar? Si para entonces hay referencia guardada, ¿se borra?
5. ¿Qué se exige en accesibilidad? Como mínimo: teclado, lector de pantalla, contraste y texto ampliado.
6. ¿Cómo se avisa de un fallo de seguridad y durante cuánto tiempo se corrige una versión? `CONTRIBUTING.md` habla de un canal privado que todavía no existe.
7. ¿Qué funciones de la 0.4 a la 0.8 son imprescindibles? Las experimentales no lo son.

Queda fuera hacer los instaladores, publicar nada y añadir actualizaciones automáticas.

## Criterios de aceptación

- [ ] `ROADMAP.md` recoge los sistemas soportados y los requisitos de la 1.0.
- [ ] Una lista de comprobación cubre instalar, abrir, usar y desinstalar en cada sistema soportado, con qué archivos quedan después.
- [ ] #10 está resuelta antes de crear el primer ejecutable de Windows.
- [ ] La decisión sobre la firma indica su coste y quién la gestiona.
- [ ] Están creadas las tareas de la v1.0: instalador de Windows, paquete de Linux, accesibilidad, documentación de uso y validación final.

## Verificación

Repasar la lista de comprobación entre los dos. Las pruebas de instalación se harán en sus propias tareas, en una máquina virtual o en un usuario de prueba.

## Coordinación

Responsables: los dos. Dani prepara la parte de Windows y Angel la de Linux. Rama sugerida: `docs/requisitos-1.0`.
