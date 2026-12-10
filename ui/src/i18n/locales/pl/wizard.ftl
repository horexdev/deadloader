# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Postęp konfiguracji
wizard-caption-setup = Pierwsza konfiguracja
wizard-caption-changed = Zaktualizowana informacja
wizard-caption-catalog = Włączanie katalogu
wizard-caption-review = Informacja przy pierwszym uruchomieniu
wizard-language = Język
wizard-step-welcome = Powitanie
wizard-step-risks = Ryzyko
wizard-step-network = Sieć
wizard-step-privacy = Prywatność
wizard-step-updates = Aktualizacje
wizard-step-setup = Konfiguracja
wizard-step-of = Krok { $n } z 6
wizard-changed-of =
    { $count ->
        [one] { $count } zmieniony krok
        [few] { $count } zmienione kroki
       *[other] { $count } zmienionych kroków
    }
wizard-meta-changed = Zmieniony
wizard-meta-kept = Bez zmian
wizard-back = Wstecz
wizard-next = Dalej
wizard-finish = Zakończ konfigurację
wizard-continue = Kontynuuj
wizard-close = Zamknij
wizard-cancel = Anuluj
wizard-to-catalog = Następnie otworzy się katalog.
wizard-to-library = Następnie otworzy się biblioteka (tryb lokalny).

# Step 1
wizard-s1-title = Witaj w deadloader
wizard-s1-lead = deadloader instaluje mody do Deadlock z GameBanana lub z twojego komputera i pokazuje każdą zmianę, którą wprowadza.
wizard-f1a = Dodaje pliki modów do folderu modów i trzy wiersze do
wizard-f1b = (pliku gry, który każe Deadlock wczytywać mody).
wizard-f2 = Przycisk Przywróć w Ustawieniach usuwa z gry pliki i wiersze deadloader.
wizard-f3a = Wszystkie jego dane zostają w folderze
wizard-f3b = obok
wizard-f3c = .
wizard-f4 = deadloader nie jest powiązany z Valve ani GameBanana.
wizard-f5 = Wolne oprogramowanie na licencji GPL-3, bez jakiejkolwiek gwarancji.
wizard-licence = Licencja (GPL-3)
wizard-source = Kod źródłowy

# Step 2
wizard-s2-title = Mody na własne ryzyko
wizard-r1 = Valve nie ma oficjalnych zasad dotyczących modów w Deadlock. Korzystanie z modów to twoja decyzja i twoje ryzyko.
wizard-r2 = Aktualizacje gry mogą psuć mody. deadloader konfiguruje się ponownie po aktualizacji, ale mod może nie działać, dopóki autor go nie zaktualizuje.
wizard-r3 = Mody tworzą inni ludzie na własnych licencjach. deadloader nie może ręczyć za ich zawartość. Przy każdym pliku pokazuje wynik skanowania antywirusowego GameBanana.
wizard-agree = Rozumiem, że deadloader zmienia pliki gry i że używam modów na własne ryzyko.
wizard-agree-note = Tym potwierdzasz kroki 1 i 2. Bez tego nie można kontynuować.
wizard-agree-error = Zaznacz to pole, aby kontynuować.
wizard-agree-reason = Najpierw zaznacz pole.

# Step 3
wizard-s3-title = Sieć i GameBanana
wizard-s3-lead = Katalog korzysta z nieoficjalnego API GameBanana. Łączy się z tymi hostami:
wizard-hosts = Hosty
wizard-host-api = katalog i strony modów
wizard-host-images = miniatury i galeria
wizard-host-files = pobrania
wizard-host-cache = pobrania (files.gamebanana.com przekierowuje tutaj)
wizard-host-new = Nowy
wizard-s3-images = Obrazy z innych hostów w opisach modów wczytują się dopiero, gdy zezwolisz na każdy host. Każde żądanie widać w zakładce
wizard-s3-images-end = .
wizard-activity = Aktywność
wizard-s3-tos = Korzystanie z katalogu oznacza korzystanie z GameBanana: obowiązują ich warunki korzystania, a GameBanana wymaga, aby użytkownicy mieli co najmniej 13 lat.
wizard-tos = Warunki korzystania z GameBanana
wizard-choice = Jak chcesz zacząć?
wizard-use-catalog = Używaj katalogu
wizard-use-catalog-text = Przeglądaj i instaluj mody z GameBanana. deadloader łączy się z hostami powyżej.
wizard-local = Nie teraz (tryb lokalny)
wizard-local-text = deadloader nie łączy się z internetem, a mody dodajesz ze swojego komputera. Katalog możesz włączyć później w Ustawieniach.
wizard-choice-error = Wybierz jedną z dwóch opcji.
wizard-choice-reason = Najpierw wybierz opcję.
wizard-last-time = Twój poprzedni wybór
wizard-changed-title = Co się zmieniło ({ $date })
wizard-changed-foot = Pozostałe kroki potwierdzono { $date }. Nie zmieniły się.

# Step 4
wizard-s4-title = Twoja prywatność
wizard-p1 = Bez konta i bez telemetrii. deadloader wysyła żądania z poprzedniego kroku oraz sprawdzanie aktualizacji, jeśli włączysz je w następnym.
wizard-p1-local = Bez konta i bez telemetrii. Wybrano tryb lokalny, więc deadloader nie łączy się z internetem.
wizard-p2a = Dzienniki zostają na tym komputerze, w folderze
wizard-p2b = — i ukrywają twoją nazwę użytkownika Windows:
wizard-p3 = Okno korzysta z Microsoft WebView2, który jest częścią systemu Windows i jest przez niego aktualizowany. deadloader wyłącza jego funkcje online.
wizard-p4 = Co zrobił deadloader, zawsze sprawdzisz w zakładce
wizard-p4-end = .

# Step 5
wizard-s5-title = Aktualizacje deadloader
wizard-u1 = Przy uruchomieniu deadloader może sprawdzać na GitHubie, czy jest nowsza wersja.
wizard-updates-label = Sprawdzaj na GitHubie nowe wersje deadloader przy uruchomieniu
wizard-updates-on = Wł.
wizard-updates-off = Wył. (domyślnie)
wizard-updates-na = Niedostępne w trybie lokalnym
wizard-u2a = Gdy włączone, deadloader przy każdym uruchomieniu wysyła jedno żądanie do
wizard-u2b = i informuje, czy jest nowa wersja.
wizard-u3 = Aktualizujesz ręcznie: nową wersję pobierasz z GitHuba samodzielnie. deadloader nie podmienia własnych plików.
wizard-u4 = Niedostępne w trybie lokalnym, w którym deadloader nie łączy się z internetem. Aby z tego korzystać, włącz katalog w Ustawieniach.
wizard-u5 = Możesz to zmienić później w Ustawienia → Ogólne.

# Step 6
wizard-s6-title = Konfiguracja
wizard-s6-lead = deadloader poszukał gry Deadlock i sprawdził kilka rzeczy. Nic jeszcze nie zostało zmienione. Wszystko to możesz zmienić później w Ustawieniach.
wizard-checking = Sprawdzanie…
wizard-topic-game = Gra
wizard-topic-exe = Położenie deadloader
wizard-topic-disk = Miejsce na dysku
wizard-topic-foreign = Folder modów
wizard-topic-gameinfo = Plik gry dla modów
wizard-game-found = Znaleziono Deadlock
wizard-game-chosen = Wybrano folder
wizard-change = Zmień…
wizard-game-missing = Nie znaleziono Deadlock
wizard-game-missing-text = Steam lub Deadlock nie są zainstalowane albo folder gry został przeniesiony. Wybierz folder gry teraz lub później w Ustawienia → Gra.
wizard-browse = Przeglądaj…
wizard-browse-title = Wybierz folder gry
wizard-help = Pomoc
wizard-help-a = W Steam: kliknij prawym przyciskiem Deadlock → Zarządzaj → Przeglądaj pliki lokalne. Wybierz ten folder. Zwykle kończy się na
wizard-help-b = .
wizard-exe-ok = W stałym folderze
wizard-exe-downloads = deadloader jest w folderze Pobrane
wizard-exe-desktop = deadloader jest na pulpicie
wizard-exe-warn-a = Jego dane leżą obok exe, więc sprzątanie usunęłoby twoją bibliotekę i profile. Zamknij deadloader, przenieś cały folder w stałe miejsce, na przykład
wizard-exe-warn-b = , i uruchom go stamtąd.
wizard-open-folder = Otwórz folder
wizard-opened = Otwarto w Eksploratorze
wizard-linked = Mody są linkowane i nie zajmują dodatkowego miejsca na dysku
wizard-linked-text = deadloader i Deadlock są na tym samym dysku ({ $drive }).
wizard-copied = Mody będą kopiowane
wizard-copied-text = deadloader jest na { $data }, a Deadlock na { $game }. Każdy włączony mod zajmie miejsce drugi raz. W bibliotece takie mody są oznaczone jako „Skopiowany”.
wizard-learn-more = Więcej informacji
wizard-drives-more = Link pozwala grze używać pliku z biblioteki bez drugiej kopii. Windows linkuje pliki tylko na tym samym dysku. Jeśli deadloader też będzie na { $game }, nic nie zostanie skopiowane.
wizard-foreign-none = Brak innych plików w folderze modów
wizard-foreign-none-text = W folderze modów nie ma plików z innych programów.
wizard-foreign-some =
    { $count ->
        [one] { $count } inny plik w folderze modów
        [few] { $count } inne pliki w folderze modów
       *[other] { $count } innych plików w folderze modów
    }
wizard-foreign-some-text = Prawdopodobnie dodał je inny menedżer modów lub ręczna instalacja. deadloader zostawi je bez zmian. Możesz je później przejrzeć w bibliotece.
wizard-show-files = Pokaż pliki
wizard-hide-files = Ukryj pliki
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Zostanie skonfigurowany
wizard-gi-setup-a = deadloader doda trzy linie do
wizard-gi-setup-b = przy pierwszym zastosowaniu modów. Teraz nic się nie zmienia.
wizard-gi-ours = Już skonfigurowany
wizard-gi-ours-text = Linie deadloader już tam są.
wizard-gi-foreign = Zmieniony przez inny program
wizard-gi-foreign-text = Plik nie zgadza się z oryginałem. Często robi to Deadlock Mod Manager. deadloader nie nadpisuje zmian innych programów i po konfiguracji wyjaśni, co zrobić.
wizard-what-is = Co to jest?
wizard-gi-more = to plik gry, który mówi Deadlock, jakie foldery wczytać. Zwykle naprawia to weryfikacja plików gry w Steam. Potem deadloader doda swoje wiersze.

# E1
wizard-nw-title = deadloader nie może zapisać swoich danych.
wizard-nw-why-a = Windows nie pozwala zapisywać plików w folderze z
wizard-nw-why-b = (na przykład w Program Files).
wizard-nw-path = Folder deadloader
wizard-nw-do = Co zrobić
wizard-nw-s1 = Zamknij deadloader.
wizard-nw-s2a = Przenieś cały folder w miejsce, w którym można zapisywać pliki, na przykład
wizard-nw-s2b = . Nie używaj Program Files.
wizard-nw-s3a = Uruchom
wizard-nw-s3b = z nowego miejsca.
wizard-nw-why-folder = deadloader trzyma wszystko obok exe. Nic nie jest rozrzucone po komputerze, a usunięcie folderu całkowicie usuwa deadloader.
wizard-nw-details = Szczegóły
wizard-nw-copy = Kopiuj szczegóły
wizard-nw-copied = Skopiowano
wizard-nw-no-log = Nie zapisano w dzienniku, bo deadloader nie może tam zapisywać plików.
wizard-exit = Zakończ
