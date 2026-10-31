# Usar dos versiones de RimWorld en paralelo

Cada instancia marcada como **Versión aparte del juego** usa una instalación
concreta y datos propios. Por ejemplo, puedes conservar un pack medieval en 1.6
y otro en 1.7.

## Obtener una copia de otra versión

1. Cierra el juego. En la biblioteca de Steam, abre las **Propiedades** de
   RimWorld y entra en **Versiones del juego y betas** (o **Betas**, según el
   idioma del cliente).
2. Selecciona la rama de la versión que necesitas y espera a que Steam termine
   de descargarla. Las ramas disponibles y sus nombres dependen de Ludeon;
   comprueba el archivo `Version.txt` de la instalación.
3. Abre los archivos locales desde Steam y **copia la carpeta completa del
   juego** a una ubicación fuera de la carpeta administrada por Steam, por
   ejemplo `D:/Games/RimWorld-1.6`. Incluye el ejecutable, `Data`, `Version.txt`
   y el contenido instalado que quieras conservar.
4. En Steam, vuelve a la rama habitual y espera a que termine de actualizarse.
   La carpeta copiada conserva la versión anterior.

Steam documenta el selector de ramas en su
[guía oficial de betas](https://partner.steamgames.com/doc/store/application/branches?language=english).
Consulta también los [anuncios oficiales de RimWorld](https://steamcommunity.com/app/294100/announcements)
para conocer las versiones publicadas.

## Configurar Oxisort

1. Crea una instancia (por ejemplo, **Medieval**) y marca **Versión aparte del
   juego**. También puedes hacerlo en **Editar instancia** para una existente.
2. Selecciona la carpeta copiada. Si quieres usar la lista de mods y preferencias
   actuales como punto de partida, deja marcada la opción de copiarlas.
3. Guarda. Oxisort crea `<configuración de Oxisort>/<instancia>/game-data/`,
   enlaza su subcarpeta `Config` con la instancia y añade automáticamente el
   argumento `-savedatafolder` correspondiente. Las partidas irán en `Saves`
   dentro de esa carpeta de datos.
4. Usa **Jugar** desde Oxisort para arrancar el ejecutable de la copia elegida.
   Se conservan tus argumentos, variables de entorno y programa intermediario
   de las opciones de lanzamiento. El lanzamiento de esta instancia siempre
   es directo, aunque antes estuviera configurada para Steam.

La copia inicial incluye `ModsConfig.xml`, `Prefs.xml` y `KeyPrefs.xml` cuando
existen; no copia partidas. Las copias existentes en el destino no se sobrescriben.
Si no copias la configuración, el juego la creará al iniciarse (Oxisort también
puede guardar una lista nueva). El selector y las tarjetas muestran la versión
leída de la carpeta del juego, como **Medieval · 1.6**.

Los mods externos de la instancia de origen, incluidos los de Workshop, siguen
estando disponibles. Workshop sigue siendo compartido y Steam puede actualizar
su contenido: conservar una copia del juego no congela los mods. Revisa los
avisos de compatibilidad y usa el filtro **Versión no compatible** para ver los
mods activos que no declaran soporte para esa versión. Se respetan los avisos
ignorados y las excepciones de la base «No Version Warning».

Clonar o restaurar una instancia con datos propios vuelve a enlazarlos a la
carpeta de la nueva instancia. Sus copias de seguridad incluyen estos datos;
el ejecutable y los mods externos no se incluyen. **Eliminar esa instancia
elimina también sus datos propios y las partidas guardadas dentro de ellos**;
haz una copia de seguridad si quieres conservarlos. La instalación del juego y
la carpeta de datos habitual de RimWorld permanecen donde estaban.
