# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Nawigacja główna
nav-catalog = Katalog
nav-library = Biblioteka
nav-profiles = Profile
nav-downloads = Pobieranie
nav-activity = Aktywność
nav-settings = Ustawienia
nav-downloads-count = Pobieranie · { $count }
sidebar-collapse = Zwiń pasek boczny
sidebar-collapse-hint = Zwiń pasek boczny. F6 przełącza między paskiem bocznym a stroną
sidebar-expand = Rozwiń pasek boczny
sidebar-close = Zamknij pasek boczny
profile-applied = W grze
profile-not-applied = Jeszcze nie w grze
profile-button = Profil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Zobacz zmiany
profile-see-changes =
    { $count ->
        [one] Zobacz { $count } zmianę
        [few] Zobacz { $count } zmiany
        [many] Zobacz { $count } zmian
       *[other] Zobacz { $count } zmiany
    }
game-found = Znaleziono Deadlock
game-running = Deadlock działa
game-missing = Nie znaleziono Deadlock
game-on-drive = Deadlock na { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Kliknij, aby otworzyć Ustawienia → Gra
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = online
status-offline = offline
status-local = tryb lokalny
network-offline = Offline
network-title-online = Online. Kliknij, aby otworzyć Aktywność
network-title-running =
    Online. { $count ->
        [one] Trwa { $count } żądanie
        [few] Trwają { $count } żądania
        [many] Trwa { $count } żądań
       *[other] Trwa { $count } żądania
    }. Kliknij, aby otworzyć Aktywność
network-title-offline = Offline. Wyświetlany jest katalog zapisany o { $time }. Kliknij, aby otworzyć Aktywność
network-title-local = Tryb lokalny. Brak żądań sieciowych. Kliknij, aby otworzyć Aktywność
play = Graj
play-applying = Stosowanie…
play-running = Deadlock jest już uruchomiony
play-missing = Nie znaleziono gry Deadlock. Najpierw wybierz folder gry
window-minimize = Minimalizuj
window-maximize = Maksymalizuj
window-close = Zamknij
play-confirm-title = Zastosować { $profile } i uruchomić Deadlock?
play-confirm-off =
    { $count ->
        [one] 1 mod zostanie wyłączony:
        [few] { $count } mody zostaną wyłączone:
        [many] { $count } modów zostanie wyłączonych:
       *[other] { $count } modu zostanie wyłączone:
    }
play-confirm-on =
    { $count ->
        [one] 1 mod zostanie włączony: { $mods }.
        [few] { $count } mody zostaną włączone: { $mods }.
        [many] { $count } modów zostanie włączonych: { $mods }.
       *[other] { $count } modu zostanie włączone: { $mods }.
    }
play-confirm-keep = { $applied } zostaje w twoich profilach. Możesz do niego wrócić w każdej chwili.
play-confirm-cancel = Anuluj
play-confirm-play = Zastosuj i graj
toast-dismiss = Odrzuć

# What the start found (toasts).
notice-swept = Usunięto pozostałe pliki biblioteki, których nie używał żaden mod: { $count }
notice-broken-profiles = Profile, których nie udało się odczytać: { $names }
notice-broken-profiles-text = Ich pliki pozostały bez zmian.
notice-settings-corrected = Niektóre ustawienia przywrócono do wartości domyślnych
notice-settings-corrected-text = W zapisanej postaci nie dało się ich użyć: { $fields }.
notice-open-profiles = Otwórz Profile
notice-open-settings = Otwórz Ustawienia
