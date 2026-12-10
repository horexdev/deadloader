# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Navigazione principale
nav-catalog = Catalogo
nav-library = Libreria
nav-profiles = Profili
nav-downloads = Download
nav-activity = Attività
nav-settings = Impostazioni
nav-pending = Modifiche in sospeso
nav-pending-count = Modifiche in sospeso: { $count }
nav-downloads-count = Download · { $count }
sidebar-collapse = Comprimi la barra laterale
sidebar-expand = Espandi la barra laterale
sidebar-close = Chiudi la barra laterale
profile-applied = Applicato al gioco
profile-not-applied = Selezionato · non applicato
profile-button = Profilo { $name } · { $state }
game-found = Deadlock trovato
game-running = Deadlock è in esecuzione
game-missing = Deadlock non trovato
game-on-drive = { $status } · { $drive }
game-at-path = { $status } — { $path }
network-online = Online
network-offline = Offline
network-offline-detail = catalogo salvato alle { $time }
network-local = Modalità locale
network-local-detail = nessuna richiesta
network-title-online = Online — apri Attività
network-title-running =
    Online — { $count ->
        [one] { $count } richiesta in corso
       *[other] { $count } richieste in corso
    } — apri Attività
network-title-offline = Offline — catalogo salvato alle { $time } — apri Attività
network-title-local = Modalità locale — nessuna richiesta di rete — apri Attività
play = Gioca
play-applying = Applicazione…
play-running = Deadlock è già in esecuzione
play-missing = Deadlock non è stato trovato — scegli prima la cartella del gioco
window-minimize = Riduci a icona
window-maximize = Ingrandisci
window-close = Chiudi
play-confirm-title = Applicare { $profile } e avviare Deadlock?
play-confirm-off =
    { $count ->
        [one] 1 mod verrà disattivato:
       *[other] { $count } mod verranno disattivati:
    }
play-confirm-on =
    { $count ->
        [one] 1 mod verrà attivato: { $mods }.
       *[other] { $count } mod verranno attivati: { $mods }.
    }
play-confirm-keep = { $applied } resta nei tuoi profili: puoi tornarci in qualsiasi momento.
play-confirm-cancel = Annulla
play-confirm-play = Applica e gioca
toast-dismiss = Ignora

# What the start found (toasts).
notice-swept = Eliminati i file rimasti nella libreria che nessun mod usava: { $count }.
notice-broken-profiles = Profili che non è stato possibile leggere: { $names }.
notice-broken-profiles-text = I loro file restano come sono.
notice-settings-corrected = Alcune impostazioni sono tornate ai valori predefiniti.
notice-settings-corrected-text = Così come erano scritte non si potevano usare: { $fields }.
notice-open-profiles = Apri Profili
notice-open-settings = Apri Impostazioni
