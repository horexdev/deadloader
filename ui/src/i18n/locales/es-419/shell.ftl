# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Navegación principal
nav-catalog = Catálogo
nav-library = Biblioteca
nav-profiles = Perfiles
nav-downloads = Descargas
nav-activity = Actividad
nav-settings = Configuración
nav-downloads-count = Descargas · { $count }
sidebar-collapse = Contraer la barra lateral
sidebar-collapse-hint = Contraer la barra lateral. F6 cambia entre la barra lateral y la página
sidebar-expand = Expandir la barra lateral
sidebar-close = Cerrar la barra lateral
profile-applied = En el juego
profile-not-applied = Aún no está en el juego
profile-button = Perfil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Ver cambios
profile-see-changes =
    { $count ->
        [one] Ver { $count } cambio
       *[other] Ver { $count } cambios
    }
game-found = Deadlock encontrado
game-running = Deadlock está abierto
game-missing = Deadlock no encontrado
game-on-drive = Deadlock en { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Haz clic para abrir Configuración → Juego
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = en línea
status-offline = sin conexión
status-local = modo local
network-offline = Sin conexión
network-title-online = En línea. Haz clic para abrir Actividad
network-title-running =
    En línea. { $count ->
        [one] { $count } solicitud en curso
       *[other] { $count } solicitudes en curso
    }. Haz clic para abrir Actividad
network-title-offline = Sin conexión. Se muestra el catálogo guardado a las { $time }. Haz clic para abrir Actividad
network-title-local = Modo local. Sin solicitudes de red. Haz clic para abrir Actividad
play = Jugar
play-applying = Aplicando…
play-running = Deadlock ya se está ejecutando
play-missing = No se encontró Deadlock. Elige primero la carpeta del juego
window-minimize = Minimizar
window-maximize = Maximizar
window-close = Cerrar
play-confirm-title = ¿Aplicar { $profile } e iniciar Deadlock?
play-confirm-off =
    { $count ->
        [one] Se desactivará 1 mod:
       *[other] Se desactivarán { $count } mods:
    }
play-confirm-on =
    { $count ->
        [one] Se activará 1 mod: { $mods }.
       *[other] Se activarán { $count } mods: { $mods }.
    }
play-confirm-keep = { $applied } sigue en tus perfiles. Puedes volver a él cuando quieras.
play-confirm-cancel = Cancelar
play-confirm-play = Aplicar y jugar
toast-dismiss = Descartar

# What the start found (toasts).
notice-swept = Se eliminaron archivos sobrantes de la biblioteca que ningún mod usaba: { $count }
notice-broken-profiles = Perfiles que no se pudieron leer: { $names }
notice-broken-profiles-text = Sus archivos quedan como están.
notice-settings-corrected = Algunas opciones de configuración volvieron a sus valores predeterminados
notice-settings-corrected-text = No se podían usar tal como estaban escritas: { $fields }.
notice-open-profiles = Abrir Perfiles
notice-open-settings = Abrir Configuración
