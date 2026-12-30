# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Hauptnavigation
nav-catalog = Katalog
nav-library = Bibliothek
nav-profiles = Profile
nav-downloads = Downloads
nav-activity = Aktivität
nav-settings = Einstellungen
nav-downloads-count = Downloads · { $count }
sidebar-collapse = Seitenleiste einklappen
sidebar-collapse-hint = Seitenleiste einklappen. F6 wechselt zwischen Seitenleiste und Seite
sidebar-expand = Seitenleiste ausklappen
sidebar-close = Seitenleiste schließen
profile-applied = Im Spiel
profile-not-applied = Noch nicht im Spiel
profile-button = Profil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Änderungen ansehen
profile-see-changes =
    { $count ->
        [one] { $count } Änderung ansehen
       *[other] { $count } Änderungen ansehen
    }
game-found = Deadlock gefunden
game-running = Deadlock läuft
game-missing = Deadlock nicht gefunden
game-on-drive = Deadlock auf { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Klicke, um Einstellungen → Spiel zu öffnen
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = online
status-offline = offline
status-local = lokaler Modus
network-offline = Offline
network-title-online = Online. Klicke, um die Aktivität zu öffnen
network-title-running =
    Online. { $count ->
        [one] { $count } Anfrage läuft
       *[other] { $count } Anfragen laufen
    }. Klicke, um die Aktivität zu öffnen
network-title-offline = Offline. Du siehst den Katalog, der um { $time } gespeichert wurde. Klicke, um die Aktivität zu öffnen
network-title-local = Lokaler Modus. Keine Netzwerkanfragen. Klicke, um die Aktivität zu öffnen
play = Spielen
play-applying = Wird angewendet…
play-running = Deadlock läuft bereits
play-missing = Deadlock wurde nicht gefunden. Wähle zuerst den Spielordner
window-minimize = Minimieren
window-maximize = Maximieren
window-close = Schließen
play-confirm-title = { $profile } anwenden und Deadlock starten?
play-confirm-off =
    { $count ->
        [one] 1 Mod wird deaktiviert:
       *[other] { $count } Mods werden deaktiviert:
    }
play-confirm-on =
    { $count ->
        [one] 1 Mod wird aktiviert: { $mods }.
       *[other] { $count } Mods werden aktiviert: { $mods }.
    }
play-confirm-keep = { $applied } bleibt in deinen Profilen. Du kannst jederzeit zurückwechseln.
play-confirm-cancel = Abbrechen
play-confirm-play = Anwenden und spielen
toast-dismiss = Ausblenden

# What the start found (toasts).
notice-swept = Übrig gebliebene Bibliotheksdateien gelöscht, die kein Mod verwendet hat: { $count }
notice-broken-profiles = Profile, die nicht gelesen werden konnten: { $names }
notice-broken-profiles-text = Ihre Dateien bleiben unverändert.
notice-settings-corrected = Einige Einstellungen wurden auf die Standardwerte zurückgesetzt
notice-settings-corrected-text = So, wie sie eingetragen waren, ließen sie sich nicht verwenden: { $fields }.
notice-open-profiles = Profile öffnen
notice-open-settings = Einstellungen öffnen
