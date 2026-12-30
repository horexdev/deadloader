## Notifications

n1 = Deadlock se actualizó. Los mods vuelven a estar activos
    .why = Cada actualización del juego desactiva los mods. deadloader los volvió a activar.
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
        [completed] Se completó un cambio que se había interrumpido
       *[undone] Se deshizo un cambio interrumpido. La carpeta del juego quedó como estaba
    }
n6 =
    { $count ->
        [one] Hay { $count } archivo en la carpeta de mods que deadloader no agregó
       *[other] Hay { $count } archivos en la carpeta de mods que deadloader no agregó
    }
n7 =
    { $when ->
        [today] Sin conexión. Se muestra el catálogo guardado a las { $saved }
       *[earlier] Sin conexión. Se muestra el catálogo guardado el { $saved }
    }
    .why = Las descargas se reanudan cuando vuelves a estar en línea.
n8 =
    { $count ->
        [one] Perfil “{ $name }” aplicado. { $count } mod activado
       *[other] Perfil “{ $name }” aplicado. { $count } mods activados
    }
n9 = deadloader { $version } está disponible
n10 = El modo local está activado
    .why = El catálogo está desactivado y deadloader no se conecta a Internet.
n11 = deadloader y Deadlock están en unidades distintas, así que los mods se copian
    .why = Esto ocupa { $size } más de espacio en disco.
n12 =
    { $count ->
        [one] Deadlock se cerró. Se aplicó { $count } cambio
       *[other] Deadlock se cerró. Se aplicaron { $count } cambios
    }

## Errors: what happened, why, what to do

e1 = deadloader no puede guardar sus datos.
    .why =
        { $reason ->
            [access_denied] Windows no permite guardar archivos en la carpeta de deadloader.exe, por ejemplo dentro de “Archivos de programa” (Program Files).
            [in_use] Otro programa, a menudo un antivirus, tiene abierto uno de los archivos de deadloader.
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] Cierra los demás programas y vuelve a intentarlo.
           *[other] Mueve la carpeta de deadloader a un lugar donde puedas guardar archivos, por ejemplo D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam no se abrió.
       *[other] No se encontró Deadlock.
    }
    .why =
        { $reason ->
            [steam] Es posible que Steam no esté instalado en esta PC.
           *[other] Steam o Deadlock no están instalados, o la carpeta del juego se movió.
        }
    .todo =
        { $reason ->
            [steam] Abre Steam por tu cuenta y continúa allí.
           *[other] Elige tú la carpeta del juego.
        }
e3 = Otro programa modificó gameinfo.gi, un archivo del juego.
    .why = Tus mods no se cargarán hasta que se restaure el archivo. Deadlock Mod Manager suele modificarlo.
    .todo = Verifica los archivos del juego en Steam. deadloader se encarga del resto.
e4 = No se puede mostrar el catálogo.
    .why = Tu biblioteca y tus perfiles siguen funcionando.
    .todo = Verifica si hay una actualización de deadloader o vuelve a intentarlo más tarde.
e5 = GameBanana tiene problemas en este momento.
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
        [local_mode] El modo local está activado, así que deadloader no se conecta a Internet.
        [download] El mod no se descargó.
       *[other] deadloader no pudo conectarse.
    }
    .todo =
        { $reason ->
            [local_mode] Activa el catálogo en Configuración para descargar mods.
           *[other] Revisa tu conexión a Internet y vuelve a intentarlo.
        }
e7 = El archivo descargado está dañado.
    .todo = Descárgalo de nuevo.
e8 =
    { $reason ->
        [not_a_vpk] El archivo del mod está dañado.
       *[damaged] No se puede descomprimir el archivo.
    }
    .why =
        { $reason ->
            [not_an_archive] No es un archivo ZIP, 7z ni RAR.
            [encrypted] Está protegido con contraseña.
            [unsupported] deadloader no sabe abrir archivos de este tipo.
            [not_a_vpk] deadloader no puede leer { $entry }.
           *[damaged] Parece que está dañado.
        }
    .todo =
        { $reason ->
            [encrypted] Descomprímelo tú y agrega el archivo .vpk con “Agregar desde tu PC”.
            [unsupported] Descomprímelo tú y agrega el archivo .vpk con “Agregar desde tu PC”.
           *[damaged] Prueba con otro archivo de este mod o avísale a su autor.
        }
e9 =
    { $reason ->
        [ratio] Este archivo comprimido puede ser peligroso.
       *[other] El archivo comprimido es demasiado grande.
    }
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
            [ratio] { $entry } está empaquetado como suelen estarlo los archivos maliciosos.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader no puede descomprimir este archivo RAR.
    .todo = Instala 7-Zip (es gratis) y vuelve a intentarlo. El archivo descargado se conserva.
e12 = No hay suficiente espacio en disco.
    .why =
        { $reason ->
            [space] Se necesitan { $needed } y solo hay { $available } libres.
           *[full] El disco está lleno.
        }
    .todo = Libera espacio o elimina versiones anteriores de mods en la Biblioteca y vuelve a intentarlo.
e13 = No se pueden aplicar los cambios mientras Deadlock se está ejecutando.
    .todo = Cierra Deadlock. deadloader aplica los cambios justo después.
e14 = Falta un archivo de mod en la biblioteca o está dañado.
    .todo = Elimina el mod e instálalo de nuevo.
e15 = No se pudo abrir el enlace.
    .why = No hay ningún navegador predeterminado configurado en Windows.
    .todo = Copia el enlace y ábrelo tú mismo.
e16 =
    { $reason ->
        [bad_address] GameBanana dio una dirección que no funciona.
       *[not_listed]
            { $site ->
                [named] deadloader no se conectó a un sitio desconocido, { $host }.
               *[unnamed] deadloader no se conectó a un sitio desconocido.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Vuelve a intentarlo más tarde.
           *[not_listed] Si confías en él, permítelo en Configuración → Avanzado.
        }
e17 = No se pudo importar el perfil.
    .why =
        { $reason ->
            [newer] Se creó con una versión más reciente de deadloader.
            [unreadable] No se puede leer el archivo. Es posible que se haya movido, eliminado o que otro programa lo tenga abierto.
           *[not_a_profile] El archivo no es un perfil de deadloader.
        }
    .todo =
        { $reason ->
            [newer] Actualiza deadloader y vuelve a importar el perfil.
            [unreadable] Verifica que el archivo siga ahí y que ningún otro programa lo tenga abierto, y vuelve a intentarlo.
           *[not_a_profile] Verifica que elegiste el archivo correcto.
        }
e18 = No se pudieron cambiar los archivos de la carpeta del juego.
    .why =
        { $reason ->
            [access_denied] Windows denegó el acceso a la carpeta del juego.
            [in_use] Otro programa está usando un archivo, como un antivirus u otro administrador de mods.
           *[other] { "" }
        }
    .todo = Cierra los demás programas y vuelve a intentarlo.
e19 = No se pudo cargar la imagen.
    .todo = Vuelve a intentarlo más tarde.
e20 = Hay demasiados mods activados.
    .why =
        { $free ->
            [one] El juego puede cargar { $free } archivo de mod más. Este perfil necesita { $wanted }.
           *[other] El juego puede cargar { $free } archivos de mod más. Este perfil necesita { $wanted }.
        }
    .todo = Desactiva algunos mods o elige menos complementos.
e21 = Ya existe un perfil llamado “{ $name }”.
    .why = Las mayúsculas no cuentan, así que “Main” y “main” son el mismo nombre.
    .todo = Elige otro nombre.
e22 = “{ $name }” no se puede usar como nombre de perfil.
    .todo = Elige otro nombre, sin punto al final y sin \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader no puede leer tu configuración.
        [manifest] deadloader no puede leer tu biblioteca.
       *[other] deadloader no puede leer su archivo { $file }.
    }
    .why =
        { $reason ->
            [newer] El archivo se guardó con una versión más reciente de deadloader.
           *[damaged] El archivo { $file } está dañado.
        }
    .todo =
        { $reason ->
            [newer] Actualiza deadloader.
           *[damaged]
                { $kind ->
                    [settings] Por ahora se usa la configuración predeterminada. El archivo se deja como está.
                    [manifest] Si en la carpeta deadloader-data hay un archivo manifest.json.bak, cierra deadloader, elimina manifest.json y cambia el nombre del archivo .bak a manifest.json.
                   *[other] Si tienes una copia de seguridad, restaura el archivo desde ella.
                }
        }
e24 = El archivo ya no está en GameBanana.
    .why = El autor lo eliminó o lo reemplazó.
    .todo = Abre la página del mod para elegir otro archivo, o busca actualizaciones del mod.
e25 = Algo falló del lado de GameBanana.
    .todo = Vuelve a intentarlo más tarde. Si sigue pasando, repórtalo en la página de GitHub de deadloader.
e26 = No se pudo reparar la cámara de este aspecto.
    .todo = Actualiza el mod si hay una versión más reciente, o déjalo desactivado. El archivo original no cambió.
e27 = El mod no se descargó.
    .why = Este archivo no está disponible en GameBanana en este momento.
    .todo = Vuelve a intentarlo más tarde o elige otro archivo en la página del mod.
internal = Algo falló en deadloader.
    .todo = Vuelve a intentarlo. Si sigue ocurriendo, repórtalo e incluye la entrada del registro de Detalles.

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
