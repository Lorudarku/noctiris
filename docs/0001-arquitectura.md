# Decisión 1 · Un repositorio con dos adaptadores

Estado propuesto para la versión 0.2.

El núcleo Rust es una biblioteca independiente de Tauri. Cada plataforma compila únicamente su lector. Los dos devuelven el mismo tipo Snapshot. La aplicación de escritorio mantiene una Session en memoria y ofrece una operación sin argumentos. La interfaz compara capturas dentro de esa sesión y dispone de una demo sin acceso al sistema.

Ventaja principal. Los desarrolladores pueden probar el núcleo sin instalar la capa gráfica y revisar el mismo contrato. El coste es que cada nueva fuente requiere documentar las diferencias entre sistemas y distinguir las fuentes que no estén disponibles. Actualmente el comparador está en JavaScript y la comparación de mayúsculas de Windows es aproximada. Si se añade una CLI, mover la comparación al núcleo y compartir casos de prueba.

Cobertura. En Linux se presupone que el directorio de configuración base es fiable. No se ofrece aislamiento ante sustituciones concurrentes de directorios por otro proceso local. En ambas plataformas el inventario puede cambiar mientras se lee. Los casos de lectura parcial y las entradas omitidas deben quedar visibles. Ni el inventario ni sus etiquetas de sesión prueban integridad o ejecución.

No se han incluido cuentas, servidor, base de datos, servicios en segundo plano ni inferencia local. La IA de desarrollo y una futura IA integrada en el producto son decisiones separadas.
