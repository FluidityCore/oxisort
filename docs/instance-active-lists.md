# Listas activas por instancia

Cada instancia conserva su orden en `<config Oxisort>/<key>/active-list.json`.
Las carpetas del juego se pueden compartir: cambiar sus rutas no reemplaza esta
lista. Las semillas de rutas y los clones copian la lista de origen si existe.
Los resúmenes y la exportación de instancias usan también la lista propia.

En la primera carga de una instancia antigua se toma la lista actual del juego.
La ausencia del archivo del juego se conserva hasta el primer guardado. La UI
muestra una sola vez por instancia el aviso de independencia; el marcador
`independent-list-notice` es persistente y el CLI no consume el aviso.

Guardar escribe con `GameAdapter::write_active`, conserva la lista propia y
registra en la carpeta de configuración del juego `.oxisort-active.json`: clave
de instancia, carpeta de Oxisort y hash estable FNV-1a del orden leído de vuelta.
El hash incluye límites de identificadores, orden y ausencia del archivo.
La carga adopta cambios externos solamente si ese recibo corresponde a la
instancia actual y el hash difiere. Antes del primer guardado no hay escritor
conocido: se conserva la instantánea migrada. Otra instancia nunca adopta esa
lista ajena. El recibo se actualiza al adoptar para reconocer futuras ediciones.

Jugar reconcilia cambios externos y publica la lista guardada si difiere de la
del juego, antes de calcular argumentos y lanzar. Se conserva el diálogo de
cambios sin guardar: lanzar sin guardar usa la lista persistida de la instancia.
La carga no publica cambios al juego; hacerlo al explorar con el CLI podría
sobrescribir la configuración que está utilizando otra instancia.

La UI y el CLI comparten reconciliación, escritura y el bloqueo
`.oxisort-active.lock` de la carpeta del juego. El CLI compara su borrador con la
lista persistida de su instancia bajo ese mismo bloqueo. Cambiar otra instancia
no causa conflictos falsos; cambiar la misma sí requiere refrescar el borrador.
La vigilancia sigue solamente raíces de mods y archivos Steam: las listas,
recibos y bloqueos de configuración no disparan reescaneos.
