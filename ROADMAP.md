# Noctiris · Hoja de ruta

Noctiris ayuda a entender qué ha cambiado en un equipo Windows o Linux. La primera pregunta es «¿qué ha cambiado en mi configuración de inicio desde que abrí la aplicación?».

**Base de trabajo** · La versión 0.3 compara lecturas durante una sesión, avisa de lo que no se puede saber porque quedaron archivos sin leer y explica qué se ha leído y cuándo. El siguiente paso es validarla en ambos sistemas. Las versiones posteriores son propuestas revisables. El estado de las tareas se consulta en GitHub Projects.

## Ahora

| Versión | Objetivo | Cómo se comprueba |
| --- | --- | --- |
| 0.1 · Antecedente | Explorar la comparación de entradas de inicio. | El prototipo da paso a la base multiplataforma. |
| 0.2 · Antecedente | Leer Run del usuario en Windows y XDG del usuario en Arch Linux. | Ambos responsables abren la app nativa desde el mismo commit, comprueban dos lecturas estables y verifican los fallos con datos de prueba. El resultado está en la [tarea V1](https://github.com/Lorudarku/noctiris/issues/4). |
| 0.3 · Validación | Distinguir una entrada retirada de otra que quizá no se ha podido leer, identificar la fuente y entender cuánto dura la referencia. | Se cumplen los casos de F03 y F06 del [catálogo funcional](docs/funcionalidades.md). Ambos responsables prueban el mismo commit en la [tarea V2](https://github.com/Lorudarku/noctiris/issues/15). |

## Siguiente versión

Está por decidir. En la [tarea U1](https://github.com/Lorudarku/noctiris/issues/14), al menos una persona ajena al proyecto prueba el panel con datos ficticios. Una sola respuesta detecta problemas, pero no demuestra que el panel se entienda en general. Con lo que diga, o con nuestro criterio si no encontramos a nadie, se decide si la siguiente versión es la 0.4 o si se adelanta la referencia guardada de la 0.5.

## Después

| Versión tentativa | Resultado para el usuario | Decisión previa |
| --- | --- | --- |
| 0.4 | Consultar procesos y software instalado en vistas separadas. | Delimitar qué puede observar cada sistema sin elevar permisos. |
| 0.5 | Comparar con una referencia local guardada voluntariamente y poder borrarla. | Acordar datos mínimos, comparación entre sesiones, caducidad y borrado. |
| 0.6 | Entender qué aplicaciones tienen conexiones activas en el propio equipo. | Definir qué metadatos son necesarios y cuándo faltan permisos. |
| 0.7 | Revisar indicadores de seguridad con su explicación. | Documentar fuente, limitaciones y situaciones ambiguas. |
| 0.8 | Revisar ajustes de privacidad por plataforma. | Elegir ajustes observables y explicar diferencias de cobertura. |
| 0.9 | Probar explicaciones opcionales con IA local. | Evaluar utilidad, consumo y precisión frente a explicaciones fijas. |
| 1.0 | Instalar, usar y desinstalar una versión estable en los sistemas soportados. | Validar distribución, accesibilidad, documentación, licencia y soporte. |

**Sin versión asignada** · Informes exportables con vista previa, CLI, avisos voluntarios, otras fuentes de inicio y posible soporte de macOS. Revisar según resultados de uso. La 1.0 puede publicarse sin funciones experimentales.

## Cómo revisamos el plan

Al cerrar un hito, contrastamos la demo con los criterios de aceptación y elegimos el objetivo siguiente. Si la principal necesidad es comparar al día siguiente, podemos adelantar la referencia persistente a procesos y software. Actualizamos esta hoja cuando cambia el alcance o el orden de las versiones.

El producto mantiene un enfoque local y de solo lectura. Una diferencia de configuración por sí sola no demuestra ejecución ni actividad maliciosa.
