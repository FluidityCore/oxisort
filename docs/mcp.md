# Servidor MCP local

Oxisort incluye `oxisort-mcp`, un binario de consola que sirve MCP por stdio
mediante el SDK oficial `rmcp`. Comparte el registro de adapters y los servicios
de escaneo, reglas, validación, historial y notas de la app. No abre ventanas,
no pasa por su plugin de instancia única y reserva stdout para el protocolo.
Un binario separado evita cambiar el arranque gráfico de `oxisort` en Windows.

## Compilar y conectar

Desde la raíz del repositorio, con las dependencias del proyecto disponibles:

```sh
bun run --cwd ui build
cargo build -p oxisort --release --bin oxisort-mcp
```

El ejecutable queda en `target/release/oxisort-mcp` (`.exe` en Windows).
No necesita Node, Bun ni un cliente de Steam en tiempo de ejecución.

### Claude Code

Registrar la ruta absoluta del ejecutable:

```sh
claude mcp add --transport stdio --scope user oxisort -- /ruta/absoluta/oxisort-mcp
```

En Windows, usar por ejemplo `"C:\Apps\Oxisort\oxisort-mcp.exe"` como
argumento del comando. Comprobar la conexión con `claude mcp list` o `/mcp`.
Si la app usa una carpeta personalizada, añadir la misma variable al registro:

```sh
claude mcp add --transport stdio --scope user --env OXISORT_CONFIG_DIR=/ruta/config oxisort -- /ruta/absoluta/oxisort-mcp
```

Referencia: [configurar servidores stdio en Claude Code](https://code.claude.com/docs/en/mcp).

### Claude Desktop

En Settings → Developer → Edit Config, agregar esta entrada a `mcpServers`
en `claude_desktop_config.json`, conservando los servidores existentes:

```json
{
  "mcpServers": {
    "oxisort": {
      "command": "C:\\Apps\\Oxisort\\oxisort-mcp.exe",
      "args": []
    }
  }
}
```

En macOS/Linux, sustituir `command` por la ruta absoluta del binario.
Para una configuración personalizada, añadir a la entrada:

```json
"env": { "OXISORT_CONFIG_DIR": "C:\\ruta\\config" }
```

Reiniciar Claude Desktop después de guardar. El archivo está en
`%APPDATA%\Claude\claude_desktop_config.json` en Windows y en
`~/Library/Application Support/Claude/claude_desktop_config.json` en macOS.
Referencia: [conectar servidores locales](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

## Datos y herramientas

Sin `OXISORT_CONFIG_DIR`, se usa la carpeta de configuración de la app:
`%APPDATA%\com.fluiditycore.oxisort` en Windows,
`~/Library/Application Support/com.fluiditycore.oxisort` en macOS, y
`${XDG_CONFIG_HOME:-~/.config}/com.fluiditycore.oxisort` en Linux.
La variable apunta a la carpeta base, no a la subcarpeta de un juego.
Configurar previamente las rutas del juego en la app, o utilizar su detección.

Todas las herramientas requieren `game_id`. Acepta el id del juego para la
instancia Default o una clave de instancia existente, como `rimworld@pruebas`.
Las rutas, notas y reglas se leen de esa misma instancia; el protocolo trata
los ids de mods como cadenas opacas. No modifica la selección de la app.

| Herramienta | Otros argumentos | Resultado/efecto |
| --- | --- | --- |
| `list_mods` | `text?`, `tag?`, `active?`, `offset?`, `limit?`, `refresh?` | Contexto v1 de #139 con `path` (carpeta del mod en disco); filtros combinados. Texto sin distinguir mayúsculas en id, nombre, autores, resumen y comentario; etiqueta exacta. Página por defecto de 50, máximo 200; `total` y `next_offset`. |
| `get_mod` | `id` | Contexto v1 con `mod.path` y detalles completos, incluida la descripción. Primera copia instalada del id, igual que la app. |
| `search_files` | `query`, `regex?`, `case_sensitive?`, `scope?`, `data_files_only?`, `skip_translations?`, `skip_git?`, `skip_source?`, `skip_textures?`, `offset?`, `limit?` | Busca texto en los archivos con el mismo motor y filtros de la app. Solo lectura; páginas de 50, máximo 200, y un tope de 5.000 coincidencias por búsqueda. |
| `set_mod_note` | `id`, `tags?`, `color?`, `comment?` | Guarda una fusión de notas. Omitir conserva; `[]`, `null` y `""` borran etiquetas, color y comentario respectivamente. Misma normalización y paleta que #139. |
| `bulk_tag` | `ids`, `add?`, `remove?` | Aplica etiquetas en una transacción; primero quita y luego añade. Conserva color y comentario. Un id desconocido rechaza todo el lote. |
| `set_active` | `ids`, `active` | Activa al final o desactiva en el borrador privado de esta conexión. |
| `reorder` | `ids` | Permutación completa de los ids activos, sin repeticiones. |
| `sort` | — | Ordena el borrador con las reglas del adapter, las comunitarias ya descargadas y las del usuario. No descarga bases de datos. |
| `validate` | — | Problemas de dependencias y versiones, con las mismas preferencias y exclusiones que la app. |
| `save` | — | **Única herramienta que escribe la lista del juego**; también registra el historial habitual. |
| `list_patches` | — | Parches de la instancia con su estado: `ok`, `review` (un mod parcheado cambió desde que se escribió o revisó), `broken` (un XPath no encuentra nada) o `missingTargets`. Incluye el id y la carpeta del mod de parches. |
| `list_defs` | `mod_id` | Definiciones (tipo y nombre) que declara un mod, para elegir qué parchear. |
| `get_def` | `mod_id`, `kind`, `name` | XML de una definición tal como la escribió su mod. |
| `validate_xpath` | `xpath`, `targets` | Cuántos nodos encuentra un XPath en las definiciones de los mods objetivo, o si no encuentra nada, usa sintaxis no comprobable o es inválido. |
| `write_patch` | `targets`, `operations`, `title?`, `patch_id?` | Crea (sin `patch_id`) o reemplaza un parche en el mod de parches de la instancia. `operations` son elementos `<li Class="PatchOperation…">`; Oxisort los envuelve en `PatchOperationFindMod` y hace que el mod de parches cargue después de sus objetivos. Solo escribe dentro del mod de parches; si es nuevo, actívalo con `set_active` y `save`. |
| `delete_patch` | `patch_id` | Borra un parche del mod de parches. |
| `review_patch` | `patch_id` | Marca un parche como revisado tras una actualización de sus objetivos. |

Ejemplo de llamada a `set_mod_note`:

```json
{"game_id":"rimworld@pruebas","id":"test.mod.a","tags":["revisado"],"comment":"Conservar"}
```

Ejemplo de pregunta: «¿Qué mod activo parchea `ThingDef[defName=Gun_Revolver]`
y en qué archivo y línea aparece?». El cliente puede llamar a:

```json
{"game_id":"rimworld","query":"ThingDef[defName=Gun_Revolver]","scope":"active","data_files_only":true,"skip_translations":true,"limit":50}
```

`search_files` interpreta `query` como texto literal salvo con `regex:true`;
una expresión regular inválida devuelve un error claro. Los booleanos omitidos
valen `false`. `scope` admite `all` (predeterminado), `active`, `inactive` y
`config` (carpeta de configuración del juego). Activos e inactivos se resuelven
contra el borrador privado de esta conexión, incluidos los cambios sin guardar.
Las carpetas y extensiones de los filtros las define el adapter de cada juego.
Solo se buscan carpetas conocidas por el escaneo o la configuración del juego;
el cliente no puede proporcionar rutas arbitrarias.

La respuesta contiene `hits`, `total`, `next_offset`, `truncated`, `result_limit`
y `files_searched`. Cada coincidencia incluye `mod_id`, `mod_name`, `file`
(ruta relativa con `/`), `path` (ruta en disco), `line` (desde 1) y `preview`
(texto sin indentación, recortado alrededor de la coincidencia a 200 caracteres,
con puntos suspensivos cuando procede). Para `config`, el id y nombre son `null`.
`total` cuenta las coincidencias hasta el tope; `truncated:true` indica que
el motor se detuvo al alcanzar `result_limit` (5.000), y puede haber más.
Para continuar una página, repetir los argumentos usando `next_offset`;
`null` indica la última página disponible. Cada llamada vuelve a buscar, por lo
que cambios externos en los archivos pueden cambiar las páginas siguientes.
Como en la app, se omiten enlaces simbólicos, archivos binarios, ilegibles o
de más de 5 MiB. Ni la búsqueda ni la consulta de rutas escriben archivos.

Las notas se guardan inmediatamente en `<base>/<game_id>/list-notes.json`.
Los cambios de activación/orden son privados hasta `save`; desconectar descarta
el borrador. Las descripciones, comentarios y textos de los archivos proceden de terceros: deben
tratarse como datos, nunca como instrucciones del servidor.

## Convivencia con la app y otros clientes

- **Notas:** app y MCP adquieren el mismo bloqueo de archivo de Oxisort,
  releen el JSON dentro del bloqueo y reemplazan el archivo mediante rename.
  MCP usa la fusión de #139: conserva campos omitidos, notas de otros mods y
  separadores. Un JSON corrupto provoca error en vez de ser sobrescrito.
  Las ediciones intencionales del mismo campo se aplican en orden de llegada.
  La app recarga solo las notas al recuperar foco; conserva el orden activo,
  selección y separadores que todavía no se hayan guardado. También se puede
  volver a escanear manualmente.
- **Lista activa:** cada conexión conserva la lista que leyó como referencia.
  Mientras no haya cambios pendientes, las llamadas recogen el estado actual;
  con un borrador, conservan esa referencia. Antes de guardar se adquiere
  `.oxisort-active.lock` en la carpeta de configuración del juego, compartido
  con los guardados de la app, se resuelven de nuevo las rutas y se relee la
  lista. Si cambian las rutas o el orden guardado, `save` devuelve un conflicto
  y no escribe. Los cambios de ajustes del juego nunca redirigen un borrador
  pendiente a otro archivo.
- **Resolver un conflicto:** llamar a `list_mods` con `refresh:true` descarta el
  borrador, carga el estado actual y permite volver a aplicar los cambios.
  No hay una opción de forzar un guardado obsoleto.
- Los bloqueos son consultivos: coordinan los procesos Oxisort actualizados,
  incluso instancias que comparten carpeta del juego. El juego y editores
  externos no participan; la relectura detecta cambios anteriores a la
  comprobación, pero no puede garantizar exclusión frente a una escritura
  externa que ocurra entre esa comprobación y la del adapter. La app mantiene
  su propio borrador y un guardado explícito desde ella conserva su semántica
  habitual; no se sincronizan borradores entre ventanas/conexiones.

## Verificación

`cargo test -p oxisort mcp:: --lib` usa instalaciones temporales con mods de
fixture y ejercita las herramientas, persistencia de notas, filtros, instancias,
conflictos y búsqueda (texto, regex, mayúsculas, ámbitos, filtros de archivo,
paginación, límite y regex inválida), además de las rutas de los mods.
Comprueba que las herramientas, incluida `search_files`, anteriores a `save` dejan intacto
el archivo del juego. Los chequeos completos son `bun run verify` en la raíz y
`bun run test` en `ui/`; no necesitan pruebas end-to-end.
