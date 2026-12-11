# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Nawigacja główna
nav-catalog = Katalog
nav-library = Biblioteka
nav-profiles = Profile
nav-downloads = Pobieranie
nav-activity = Aktywność
nav-settings = Ustawienia
nav-pending = Oczekujące zmiany
nav-pending-count = Oczekujące zmiany: { $count }
nav-downloads-count = Pobieranie · { $count }
sidebar-collapse = Zwiń pasek boczny
sidebar-collapse-hint = Zwiń pasek boczny. F6 przełącza między paskiem bocznym a stroną
sidebar-expand = Rozwiń pasek boczny
sidebar-close = Zamknij pasek boczny
profile-applied = Zastosowany w grze
profile-not-applied = Wybrany · niezastosowany
profile-button = Profil { $name } · { $state }
game-found = Znaleziono Deadlock
game-running = Deadlock jest uruchomiony
game-missing = Nie znaleziono Deadlock
game-on-drive = { $status } · { $drive }
game-at-path = { $status } · { $path }
network-online = Online
network-offline = Offline
network-offline-detail = zapisany katalog z { $time }
network-local = Tryb lokalny
network-local-detail = brak żądań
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
