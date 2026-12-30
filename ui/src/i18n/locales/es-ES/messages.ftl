## Notifications

n1 = Deadlock se ha actualizado. Los mods vuelven a estar activos
    .why = La actualización ha quitado de gameinfo.gi las líneas que cargan los mods. deadloader las ha vuelto a añadir.
n2 = { $name } instalado y activado
n3 =
    { $count ->
        [one] Hay { $count } actualización de mod disponible
       *[other] Hay { $count } actualizaciones de mods disponibles
    }
n4 = Deadlock se está ejecutando
    .why = Tus cambios se aplican cuando cierras el juego.
    .pending =
        { $count ->
            [one] { $count } cambio pendiente
           *[other] { $count } cambios pendientes
        }
n5 =
    { $reason ->
        [completed] Se ha completado un cambio que se interrumpió
       *[undone] Se ha deshecho un cambio interrumpido. La carpeta del juego está como estaba
    }
n6 =
    { $count ->
        [one] Hay { $count } archivo en la carpeta de mods que no ha añadido deadloader
       *[other] Hay { $count } archivos en la carpeta de mods que no ha añadido deadloader
    }
n7 =
    { $when ->
        [today] Sin conexión. Se muestra el catálogo guardado a las { $saved }
       *[earlier] Sin conexión. Se muestra el catálogo guardado el { $saved }
    }
    .why = Las descargas se reanudan cuando vuelves a estar en línea.
n8 =
    { $count ->
        [one] Perfil «{ $name }» aplicado. { $count } mod activado
       *[other] Perfil «{ $name }» aplicado. { $count } mods activados
    }
n9 = deadloader { $version } está disponible
n10 = El modo local está activado
    .why = El catálogo está desactivado y deadloader no se conecta a Internet.
n11 = deadloader y Deadlock están en unidades distintas, así que los mods se copian
    .why = Esto ocupa { $size } más de espacio en disco.
n12 =
    { $count ->
        [one] Deadlock se ha cerrado. Se ha aplicado { $count } cambio
       *[other] Deadlock se ha cerrado. Se han aplicado { $count } cambios
    }

## Errors: what happened, why, what to do

e1 = deadloader no puede guardar sus datos.
    .why =
        { $reason ->
            [access_denied] Windows no permite guardar archivos en la carpeta de deadloader.exe, por ejemplo dentro de «Archivos de programa» (Program Files).
            [in_use] Otro programa, a menudo un antivirus, tiene abierto uno de los archivos de deadloader.
           *[other] Windows no ha podido guardar archivos en la carpeta de deadloader.exe.
        }
    .todo =
        { $reason ->
            [in_use] Cierra los demás programas y vuelve a intentarlo.
           *[other] Mueve la carpeta de deadloader a un sitio donde puedas guardar archivos, por ejemplo D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam no se ha abierto.
       *[other] No se ha encontrado Deadlock.
    }
    .why =
        { $reason ->
            [steam] Steam no está instalado o Windows no sabe cómo abrir los enlaces de Steam.
           *[other] Steam o Deadlock no están instalados, o la carpeta del juego se ha movido.
        }
    .todo =
        { $reason ->
            [steam] Abre Steam por tu cuenta y continúa allí.
           *[other] Elige tú la carpeta del juego.
        }
e3 = Otro programa ha modificado gameinfo.gi.
    .why = El archivo no coincide con el original. Deadlock Mod Manager suele hacer esto. deadloader no sobrescribe los cambios de otro programa.
    .todo = Verifica los archivos del juego en Steam. Después, deadloader añade sus líneas.
e4 = El catálogo no está disponible.
    .why = GameBanana ha cambiado el funcionamiento de su catálogo y esta versión de deadloader no puede leerlo. Tu biblioteca y tus perfiles siguen funcionando.
    .todo = Comprueba si hay una actualización de deadloader o vuelve a intentarlo más tarde.
e5 = GameBanana está saturado.
    .why =
        { $reason ->
            [rate_limited] Demasiadas solicitudes en poco tiempo.
            [server] El servidor de GameBanana ha informado de un error.
            [not_working] GameBanana no funciona bien en este momento.
           *[other] Demasiadas solicitudes o un error del servidor.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader vuelve a intentarlo en { $retry_in_s } segundo.
                   *[other] deadloader vuelve a intentarlo en { $retry_in_s } segundos.
                }
           *[later] deadloader vuelve a intentarlo en un momento.
        }
e6 =
    { $reason ->
        [gave_up] El mod no se ha descargado.
       *[other] Error en la descarga.
    }
    .why =
        { $reason ->
            [local_mode] El modo local está activado y deadloader no se conecta a Internet.
            [dns] No se ha encontrado la dirección del servidor de descarga.
            [connect] deadloader no ha podido conectarse al servidor de descarga.
            [tls] No se ha podido establecer una conexión segura con el servidor de descarga.
            [timeout] El servidor ha tardado demasiado en responder.
            [connection_lost] Se ha perdido la conexión.
            [http_status] El servidor ha respondido con un error (HTTP { $status }).
            [gave_up] { "" }
           *[other] La descarga se ha interrumpido.
        }
    .todo =
        { $reason ->
            [local_mode] Activa el catálogo en Configuración para descargar mods.
            [gave_up] Comprueba tu conexión a Internet y vuelve a intentarlo.
           *[other] Se reanuda desde donde se quedó.
        }
e7 = El archivo descargado está dañado.
    .why =
        { $reason ->
            [size] Su tamaño no coincide con el que indica GameBanana.
           *[checksum] Su suma de comprobación no coincide con la que indica GameBanana.
        }
    .todo = Descárgalo de nuevo.
e8 = No se puede descomprimir el archivo comprimido.
    .why =
        { $reason ->
            [not_an_archive] No es un archivo comprimido ZIP, 7z ni RAR. Puede que la descarga esté incompleta.
            [damaged] El archivo comprimido está dañado.
            [encrypted] El archivo comprimido está protegido con contraseña.
            [unsupported] Usa un método de compresión que deadloader no puede leer.
            [not_a_vpk] { $entry } no es un archivo .vpk válido.
           *[other] Está dañado o usa un formato no compatible.
        }
    .todo = Prueba con otro archivo de este mod o informa del problema a su autor.
e9 = El archivo comprimido es demasiado grande para descomprimirlo de forma segura.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Descomprimido ocuparía { $unpacked }. El límite es { $limit }.
                   *[no] Descomprimido ocupa más de { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Contiene { $found } archivo de mod. El límite es { $limit }.
                   *[other] Contiene { $found } archivos de mod. El límite es { $limit }.
                }
            [ratio] { $entry } está comprimido más de { $limit } veces, algo típico de un archivo comprimido malicioso.
            [memory] Para descomprimirlo se necesitan { $needed } de memoria. El límite es { $limit }.
           *[other] Supera uno de los límites de seguridad para archivos comprimidos.
        }
    .todo =
        { $reason ->
            [memory] Prueba con otro archivo de este mod.
            [ratio] Instálalo solo si confías en su origen. Después, aumenta el límite en Configuración → Avanzado.
           *[other] Si confías en él, aumenta el límite en Configuración → Descargas.
        }
e10 = No hay archivos de mod en este archivo comprimido.
    .why =
        { $listing ->
            [files] No contiene archivos .vpk, solo { $contents }.
           *[empty] El archivo comprimido está vacío.
        }
    .todo = Prueba con otro archivo de este mod. deadloader solo instala archivos de mod .vpk.
e11 = No se pueden descomprimir archivos RAR en este PC.
    .why = La herramienta integrada de Windows no puede leer este RAR, y no se ha encontrado ni 7-Zip ni WinRAR.
    .todo = Instala 7-Zip (es gratis) y vuelve a intentarlo. El archivo descargado se conserva.
e12 = No hay suficiente espacio en disco.
    .why =
        { $reason ->
            [space] Se necesitan { $needed } y solo hay { $available } libres.
           *[full] El disco está lleno.
        }
    .todo = Libera espacio o elimina versiones antiguas de mods en la Biblioteca y vuelve a intentarlo.
e13 = No se pueden aplicar los cambios mientras Deadlock se está ejecutando.
    .why = Windows bloquea los archivos del juego mientras se ejecuta.
    .todo = Cierra Deadlock. deadloader aplica los cambios justo después.
e14 = Falta un archivo de mod en la biblioteca o está dañado.
    .why = Se ha modificado o eliminado fuera de deadloader.
    .todo = Elimina el mod e instálalo de nuevo.
e15 = No se ha podido abrir el enlace.
    .why = No hay ningún navegador predeterminado configurado en Windows.
    .todo = Copia el enlace y ábrelo tú mismo.
e16 = Solicitud bloqueada.
    .why =
        { $reason ->
            [not_https] El servidor ha redirigido a una dirección sin HTTPS. deadloader no sigue esas redirecciones.
            [bad_redirect] El servidor ha enviado una redirección que deadloader no puede seguir.
            [too_many_redirects] El servidor ha redirigido demasiadas veces.
           *[not_listed] { $host } no está en la lista de hosts permitidos, así que deadloader no se ha conectado a él.
        }
    .todo =
        { $reason ->
            [not_listed] Si confías en este host, permítelo en Configuración → Avanzado. Si no, puedes ignorar este aviso.
           *[not_https] Vuelve a intentarlo más tarde.
        }
e17 = No se ha podido importar el perfil.
    .why =
        { $reason ->
            [newer] Se creó con una versión más reciente de deadloader.
            [unreadable] No se puede leer el archivo. Puede que se haya movido, eliminado o que otro programa lo tenga abierto.
           *[not_a_profile] El archivo no es un perfil de deadloader.
        }
    .todo =
        { $reason ->
            [newer] Actualiza deadloader y vuelve a importar el perfil.
            [unreadable] Comprueba que el archivo sigue ahí y que ningún otro programa lo tiene abierto, y vuelve a intentarlo.
           *[not_a_profile] Comprueba que has elegido el archivo correcto.
        }
e18 = No se han podido cambiar los archivos de la carpeta del juego.
    .why =
        { $reason ->
            [access_denied] Windows ha denegado el acceso a la carpeta del juego.
            [in_use] Otro programa está usando un archivo, como un antivirus u otro gestor de mods.
           *[other] Windows no ha podido cambiar los archivos.
        }
    .todo = Cierra los demás programas y vuelve a intentarlo.
e19 = No se ha podido cargar la imagen.
    .why =
        { $reason ->
            [no_response] El host no ha respondido.
            [not_an_image] El archivo no es una imagen.
            [too_large] La imagen es demasiado grande.
           *[other] El host no ha enviado una imagen válida.
        }
    .todo = El marcador de posición se mantiene. Puedes volver a intentarlo.
e20 = Hay demasiados mods activados.
    .why =
        { $free ->
            [one] El juego puede cargar { $free } archivo de mod más. Este perfil necesita { $wanted }.
           *[other] El juego puede cargar { $free } archivos de mod más. Este perfil necesita { $wanted }.
        }
    .todo = Desactiva algunos mods o elige menos complementos.
e21 = Ya existe un perfil llamado «{ $name }».
    .why = Las mayúsculas no cuentan, así que «Main» y «main» son el mismo nombre.
    .todo = Elige otro nombre.
e22 = «{ $name }» no se puede usar como nombre de perfil.
    .why = Windows no lo admite como nombre de archivo. Ejemplos: CON, un punto al final o cualquiera de los caracteres \ / : * ? " < > |.
    .todo = Elige otro nombre.
e23 = deadloader no puede leer su archivo { $file }.
    .why =
        { $reason ->
            [damaged_at] El archivo está dañado (línea { $line }, columna { $column }).
            [damaged] El archivo está dañado.
            [newer] Se creó con una versión más reciente de deadloader.
           *[invalid] Su contenido no es el que espera deadloader.
        }
    .todo =
        { $kind ->
            [settings] Por ahora se usan los ajustes predeterminados. El archivo se deja tal cual.
            [manifest] Restaura manifest.json.bak o actualiza deadloader.
           *[other] Restaura el archivo desde una copia de seguridad o actualiza deadloader.
        }
e24 = El archivo ya no está en GameBanana.
    .why = El autor lo ha eliminado o sustituido.
    .todo = Abre la página del mod para elegir otro archivo, o busca actualizaciones del mod.
e25 = GameBanana ha rechazado la solicitud.
    .why = El servidor ha respondido con el código { $status }. Suele ser algo temporal.
    .todo = Vuelve a intentarlo más tarde. Si sigue ocurriendo, infórmalo en la página de GitHub de deadloader.
e26 = No se ha podido reparar la cámara de este aspecto.
    .why =
        { $reason ->
            [unsupported] Su modelo de héroe está guardado de una forma que deadloader no sabe reescribir, así que no se ha cambiado nada.
            [nothing] deadloader no ha encontrado en el archivo ningún modelo de héroe con la cámara antigua.
            [unreadable] No se ha podido leer el archivo de la biblioteca.
           *[not_repaired] La copia corregida seguía teniendo la cámara antigua, así que deadloader la ha descartado.
        }
    .todo = Actualiza el mod si su autor tiene una versión más reciente, o déjalo desactivado. El archivo original no se ha modificado.
e27 = El mod no se ha descargado.
    .why = Este archivo no está disponible en GameBanana ahora mismo.
    .todo = Vuelve a intentarlo más tarde o elige otro archivo en la página del mod.
internal = Algo ha fallado dentro de deadloader.
    .why = Es un error de deadloader. No has hecho nada mal.
    .todo = Vuelve a intentarlo. Si sigue ocurriendo, infórmalo e incluye la entrada del registro de Detalles.

## Buttons named in the texts above

action-retry = Reintentar
action-open-release-page = Abrir la página de la versión

## Shared pieces

log-entry = Entrada del registro { $id }
list-more = { $count } más

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
