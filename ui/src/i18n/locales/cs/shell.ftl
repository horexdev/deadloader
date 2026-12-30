# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Hlavní navigace
nav-catalog = Katalog
nav-library = Knihovna
nav-profiles = Profily
nav-downloads = Stahování
nav-activity = Aktivita
nav-settings = Nastavení
nav-downloads-count = Stahování · { $count }
sidebar-collapse = Sbalit postranní panel
sidebar-collapse-hint = Sbalit postranní panel. F6 přepíná mezi panelem a stránkou
sidebar-expand = Rozbalit postranní panel
sidebar-close = Zavřít postranní panel
profile-applied = Ve hře
profile-not-applied = Zatím není ve hře
profile-button = Profil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Zobrazit změny
profile-see-changes =
    { $count ->
        [one] Zobrazit { $count } změnu
        [few] Zobrazit { $count } změny
        [many] Zobrazit { $count } změny
       *[other] Zobrazit { $count } změn
    }
game-found = Deadlock nalezen
game-running = Deadlock běží
game-missing = Deadlock nenalezen
game-on-drive = Deadlock na { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Kliknutím otevřete Nastavení → Hra
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = online
status-offline = offline
status-local = místní režim
network-offline = Offline
network-title-online = Online. Kliknutím otevřete Aktivitu
network-title-running =
    Online. { $count ->
        [one] Běží { $count } požadavek
        [few] Běží { $count } požadavky
        [many] Běží { $count } požadavku
       *[other] Běží { $count } požadavků
    }. Kliknutím otevřete Aktivitu
network-title-offline = Offline. Zobrazuje se katalog uložený v { $time }. Kliknutím otevřete Aktivitu
network-title-local = Místní režim. Žádné síťové požadavky. Kliknutím otevřete Aktivitu
play = Hrát
play-applying = Používání…
play-running = Deadlock už běží
play-missing = Deadlock nebyl nalezen. Nejprve vyberte složku hry
window-minimize = Minimalizovat
window-maximize = Maximalizovat
window-close = Zavřít
play-confirm-title = Použít { $profile } a spustit Deadlock?
play-confirm-off =
    { $count ->
        [one] 1 mod bude vypnut:
        [few] { $count } mody budou vypnuty:
        [many] { $count } modu bude vypnuto:
       *[other] { $count } modů bude vypnuto:
    }
play-confirm-on =
    { $count ->
        [one] 1 mod bude zapnut: { $mods }.
        [few] { $count } mody budou zapnuty: { $mods }.
        [many] { $count } modu bude zapnuto: { $mods }.
       *[other] { $count } modů bude zapnuto: { $mods }.
    }
play-confirm-keep = { $applied } zůstane ve vašich profilech. Kdykoli se k němu můžete vrátit.
play-confirm-cancel = Zrušit
play-confirm-play = Použít a hrát
toast-dismiss = Zavřít

# What the start found (toasts).
notice-swept = Smazány zbylé soubory knihovny, které žádný mod nepoužíval: { $count }
notice-broken-profiles = Profily, které se nepodařilo přečíst: { $names }
notice-broken-profiles-text = Jejich soubory zůstaly beze změny.
notice-settings-corrected = Některá nastavení byla vrácena na výchozí hodnoty
notice-settings-corrected-text = Tak, jak byla zapsána, je nešlo použít: { $fields }.
notice-open-profiles = Otevřít profily
notice-open-settings = Otevřít nastavení
