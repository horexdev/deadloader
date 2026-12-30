## Notifications

n1 = Deadlock został zaktualizowany. Mody znów są włączone
    .why = Aktualizacja usunęła wiersze modów z pliku gameinfo.gi. deadloader dodał je ponownie.
n2 = { $name } zainstalowany i włączony
n3 =
    { $count ->
        [one] Dostępna jest { $count } aktualizacja moda
        [few] Dostępne są { $count } aktualizacje modów
        [many] Dostępnych jest { $count } aktualizacji modów
       *[other] Dostępne jest { $count } aktualizacji modów
    }
n4 = Deadlock jest uruchomiony
    .why = Twoje zmiany zostaną zastosowane po zamknięciu gry.
    .pending =
        { $count ->
            [one] { $count } zmiana oczekuje
            [few] { $count } zmiany oczekują
            [many] { $count } zmian oczekuje
           *[other] { $count } zmiany oczekuje
        }
n5 =
    { $reason ->
        [completed] Przerwana zmiana została dokończona
       *[undone] Przerwana zmiana została cofnięta. Folder gry jest taki jak wcześniej
    }
n6 =
    { $count ->
        [one] { $count } plik w folderze modów nie został dodany przez deadloader
        [few] { $count } pliki w folderze modów nie zostały dodane przez deadloader
        [many] { $count } plików w folderze modów nie zostało dodanych przez deadloader
       *[other] { $count } pliku w folderze modów nie zostało dodane przez deadloader
    }
n7 =
    { $when ->
        [today] Brak połączenia. Wyświetlany jest katalog zapisany o { $saved }
       *[earlier] Brak połączenia. Wyświetlany jest katalog zapisany { $saved }
    }
    .why = Pobieranie zostanie wznowione, gdy znów będziesz online.
n8 =
    { $count ->
        [one] Zastosowano profil „{ $name }”. Włączono { $count } mod
        [few] Zastosowano profil „{ $name }”. Włączono { $count } mody
        [many] Zastosowano profil „{ $name }”. Włączono { $count } modów
       *[other] Zastosowano profil „{ $name }”. Włączono { $count } moda
    }
n9 = Dostępny jest deadloader { $version }
n10 = Tryb lokalny jest włączony
    .why = Katalog jest wyłączony i deadloader nie łączy się z internetem.
n11 = deadloader i Deadlock są na różnych dyskach, więc mody są kopiowane
    .why = Zajmuje to dodatkowo { $size } na dysku.
n12 =
    { $count ->
        [one] Deadlock został zamknięty. Zastosowano { $count } zmianę
        [few] Deadlock został zamknięty. Zastosowano { $count } zmiany
        [many] Deadlock został zamknięty. Zastosowano { $count } zmian
       *[other] Deadlock został zamknięty. Zastosowano { $count } zmiany
    }

## Errors: what happened, why, what to do

e1 = deadloader nie może zapisać swoich danych.
    .why =
        { $reason ->
            [access_denied] Windows nie pozwala zapisywać plików w folderze z deadloader.exe, na przykład w Program Files.
            [in_use] Inny program, często antywirus, otworzył jeden z plików programu deadloader.
           *[other] Windows nie mógł zapisać plików w folderze z deadloader.exe.
        }
    .todo =
        { $reason ->
            [in_use] Zamknij inne programy i spróbuj ponownie.
           *[other] Przenieś folder deadloader w miejsce, w którym możesz zapisywać pliki, na przykład D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam się nie otworzył.
       *[other] Nie znaleziono gry Deadlock.
    }
    .why =
        { $reason ->
            [steam] Steam nie jest zainstalowany albo Windows nie wie, jak otwierać linki Steama.
           *[other] Steam lub Deadlock nie są zainstalowane albo folder gry został przeniesiony.
        }
    .todo =
        { $reason ->
            [steam] Otwórz Steama samodzielnie i kontynuuj tam.
           *[other] Wybierz folder gry samodzielnie.
        }
e3 = Inny program zmienił plik gameinfo.gi.
    .why = Plik nie zgadza się z oryginałem. Często robi to Deadlock Mod Manager. deadloader nie nadpisuje zmian innych programów.
    .todo = Zweryfikuj spójność plików gry w Steam. Potem deadloader doda swoje wiersze.
e4 = Katalog jest niedostępny.
    .why = GameBanana zmieniło sposób działania swojego katalogu i ta wersja deadloader nie potrafi go odczytać. Biblioteka i profile nadal działają.
    .todo = Sprawdź, czy jest dostępna aktualizacja programu deadloader, albo spróbuj ponownie później.
e5 = GameBanana jest przeciążone.
    .why =
        { $reason ->
            [rate_limited] Zbyt wiele żądań w krótkim czasie.
            [server] Serwer GameBanana zgłosił błąd.
            [not_working] GameBanana nie działa teraz prawidłowo.
           *[other] Zbyt wiele żądań lub błąd serwera.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader spróbuje ponownie za { $retry_in_s } sekundę.
                    [few] deadloader spróbuje ponownie za { $retry_in_s } sekundy.
                    [many] deadloader spróbuje ponownie za { $retry_in_s } sekund.
                   *[other] deadloader spróbuje ponownie za { $retry_in_s } sekundy.
                }
           *[later] deadloader za chwilę spróbuje ponownie.
        }
e6 =
    { $reason ->
        [gave_up] Mod się nie pobrał.
       *[other] Pobieranie nie powiodło się.
    }
    .why =
        { $reason ->
            [local_mode] Tryb lokalny jest włączony i deadloader nie łączy się z internetem.
            [dns] Nie znaleziono adresu serwera pobierania.
            [connect] deadloader nie mógł połączyć się z serwerem pobierania.
            [tls] Nie udało się nawiązać bezpiecznego połączenia z serwerem pobierania.
            [timeout] Serwer zbyt długo nie odpowiadał.
            [connection_lost] Połączenie zostało przerwane.
            [http_status] Serwer odpowiedział błędem (HTTP { $status }).
            [gave_up] { "" }
           *[other] Pobieranie zostało przerwane.
        }
    .todo =
        { $reason ->
            [local_mode] Włącz katalog w Ustawieniach, aby pobierać mody.
            [gave_up] Sprawdź połączenie z internetem i spróbuj ponownie.
           *[other] Zostanie wznowione od miejsca, w którym się zatrzymało.
        }
e7 = Pobrany plik jest uszkodzony.
    .why =
        { $reason ->
            [size] Jego rozmiar nie zgadza się z podanym w GameBanana.
           *[checksum] Jego suma kontrolna nie zgadza się z podaną w GameBanana.
        }
    .todo = Pobierz go ponownie.
e8 = Nie można rozpakować archiwum.
    .why =
        { $reason ->
            [not_an_archive] Plik nie jest archiwum ZIP, 7z ani RAR. Być może nie został pobrany w całości.
            [damaged] Archiwum jest uszkodzone.
            [encrypted] Archiwum jest chronione hasłem.
            [unsupported] Używa metody kompresji, której deadloader nie potrafi odczytać.
            [not_a_vpk] { $entry } nie jest prawidłowym plikiem .vpk.
           *[other] Jest uszkodzone lub ma nieobsługiwany format.
        }
    .todo = Spróbuj innego pliku tego moda albo zgłoś problem jego autorowi.
e9 = Archiwum jest zbyt duże, by bezpiecznie je rozpakować.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Po rozpakowaniu zajmowałoby { $unpacked }. Limit wynosi { $limit }.
                   *[no] Po rozpakowaniu przekracza { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Zawiera { $found } plik moda. Limit wynosi { $limit }.
                    [few] Zawiera { $found } pliki modów. Limit wynosi { $limit }.
                    [many] Zawiera { $found } plików modów. Limit wynosi { $limit }.
                   *[other] Zawiera { $found } pliku modów. Limit wynosi { $limit }.
                }
            [ratio] { $entry } jest skompresowany ponad { $limit }-krotnie, co jest typowe dla złośliwego archiwum.
            [memory] Rozpakowanie wymaga { $needed } pamięci. Limit wynosi { $limit }.
           *[other] Przekracza jeden z limitów bezpieczeństwa dla archiwów.
        }
    .todo =
        { $reason ->
            [memory] Spróbuj innego pliku tego moda.
            [ratio] Instaluj go tylko wtedy, gdy ufasz jego źródłu. Potem zwiększ limit w sekcji Ustawienia → Zaawansowane.
           *[other] Jeśli mu ufasz, zwiększ limit w sekcji Ustawienia → Pobieranie.
        }
e10 = W tym archiwum nie ma plików modów.
    .why =
        { $listing ->
            [files] Nie zawiera plików .vpk, tylko { $contents }.
           *[empty] Archiwum jest puste.
        }
    .todo = Spróbuj innego pliku tego moda. deadloader instaluje tylko pliki modów .vpk.
e11 = Na tym komputerze nie można rozpakować archiwów RAR.
    .why = Wbudowane narzędzie systemu Windows nie potrafi odczytać tego pliku RAR, a nie znaleziono 7-Zip ani WinRAR.
    .todo = Zainstaluj 7-Zip (jest darmowy) i spróbuj ponownie. Pobrany plik zostanie zachowany.
e12 = Za mało miejsca na dysku.
    .why =
        { $reason ->
            [space] Potrzeba { $needed }, a wolne jest tylko { $available }.
           *[full] Dysk jest pełny.
        }
    .todo = Zwolnij trochę miejsca albo usuń stare wersje modów w bibliotece, a potem spróbuj ponownie.
e13 = Nie można zastosować zmian, gdy Deadlock jest uruchomiony.
    .why = Windows blokuje pliki gry, dopóki ona działa.
    .todo = Zamknij Deadlock. deadloader zastosuje zmiany zaraz potem.
e14 = W bibliotece brakuje pliku moda lub jest on uszkodzony.
    .why = Został zmieniony lub usunięty poza programem deadloader.
    .todo = Usuń moda i zainstaluj go ponownie.
e15 = Nie udało się otworzyć linku.
    .why = W systemie Windows nie ustawiono domyślnej przeglądarki.
    .todo = Skopiuj link i otwórz go samodzielnie.
e16 = Żądanie zablokowane.
    .why =
        { $reason ->
            [not_https] Serwer przekierował na adres bez HTTPS. deadloader nie podąża za takimi przekierowaniami.
            [bad_redirect] Serwer wysłał przekierowanie, za którym deadloader nie może podążyć.
            [too_many_redirects] Serwer przekierowywał zbyt wiele razy.
           *[not_listed] Hosta { $host } nie ma na liście dozwolonych hostów, więc deadloader się z nim nie połączył.
        }
    .todo =
        { $reason ->
            [not_listed] Jeśli ufasz temu hostowi, zezwól na niego w sekcji Ustawienia → Zaawansowane. W przeciwnym razie możesz to zignorować.
           *[not_https] Spróbuj ponownie później.
        }
e17 = Nie udało się zaimportować profilu.
    .why =
        { $reason ->
            [newer] Został utworzony w nowszej wersji programu deadloader.
            [unreadable] Nie można odczytać pliku. Mógł zostać przeniesiony, usunięty lub otwarty przez inny program.
           *[not_a_profile] Ten plik nie jest profilem programu deadloader.
        }
    .todo =
        { $reason ->
            [newer] Zaktualizuj deadloader, a potem ponownie zaimportuj profil.
            [unreadable] Sprawdź, czy plik nadal istnieje i czy żaden inny program go nie otworzył, a potem spróbuj ponownie.
           *[not_a_profile] Sprawdź, czy to właściwy plik.
        }
e18 = Nie udało się zmienić plików w folderze gry.
    .why =
        { $reason ->
            [access_denied] Windows odmówił dostępu do folderu gry.
            [in_use] Plik jest używany przez inny program, na przykład antywirus lub inny menedżer modów.
           *[other] Windows nie mógł zmienić plików.
        }
    .todo = Zamknij inne programy i spróbuj ponownie.
e19 = Nie udało się wczytać obrazu.
    .why =
        { $reason ->
            [no_response] Host nie odpowiedział.
            [not_an_image] Ten plik nie jest obrazem.
            [too_large] Obraz jest zbyt duży.
           *[other] Host nie przesłał prawidłowego obrazu.
        }
    .todo = Symbol zastępczy pozostanie. Możesz spróbować ponownie.
e20 = Włączono zbyt wiele modów.
    .why =
        { $free ->
            [one] Gra może wczytać jeszcze { $free } plik moda. Ten profil potrzebuje { $wanted }.
            [few] Gra może wczytać jeszcze { $free } pliki modów. Ten profil potrzebuje { $wanted }.
            [many] Gra może wczytać jeszcze { $free } plików modów. Ten profil potrzebuje { $wanted }.
           *[other] Gra może wczytać jeszcze { $free } pliku modów. Ten profil potrzebuje { $wanted }.
        }
    .todo = Wyłącz część modów lub wybierz mniej dodatków.
e21 = Profil o nazwie „{ $name }” już istnieje.
    .why = Wielkość liter nie ma znaczenia, więc „Main” i „main” to ta sama nazwa.
    .todo = Wybierz inną nazwę.
e22 = Nazwy „{ $name }” nie można użyć dla profilu.
    .why = Windows nie zezwala na taką nazwę pliku. Przykłady: CON, kropka na końcu lub dowolny ze znaków \ / : * ? " < > |.
    .todo = Wybierz inną nazwę.
e23 = deadloader nie może odczytać swojego pliku { $file }.
    .why =
        { $reason ->
            [damaged_at] Plik jest uszkodzony (wiersz { $line }, kolumna { $column }).
            [damaged] Plik jest uszkodzony.
            [newer] Został utworzony w nowszej wersji programu deadloader.
           *[invalid] Jego zawartość nie jest taka, jakiej oczekuje deadloader.
        }
    .todo =
        { $kind ->
            [settings] Na razie używane są ustawienia domyślne. Plik pozostaje bez zmian.
            [manifest] Przywróć plik manifest.json.bak albo zaktualizuj deadloader.
           *[other] Przywróć plik z kopii zapasowej albo zaktualizuj deadloader.
        }
e24 = Tego pliku nie ma już na GameBanana.
    .why = Autor go usunął lub zastąpił.
    .todo = Otwórz stronę moda, aby wybrać inny plik, albo sprawdź, czy mod ma aktualizację.
e25 = GameBanana odrzuciło żądanie.
    .why = Serwer odpowiedział kodem { $status }. Zwykle jest to chwilowe.
    .todo = Spróbuj ponownie później. Jeśli to się powtarza, zgłoś to na stronie programu deadloader w serwisie GitHub.
e26 = Nie udało się naprawić kamery tej skórki.
    .why =
        { $reason ->
            [unsupported] Jej model bohatera jest zapisany w sposób, którego deadloader nie potrafi przepisać, więc nic nie zmieniono.
            [nothing] deadloader nie znalazł w pliku modelu bohatera ze starą kamerą.
            [unreadable] Nie udało się odczytać pliku w bibliotece.
           *[not_repaired] Poprawiona kopia nadal miała starą kamerę, więc deadloader ją odrzucił.
        }
    .todo = Zaktualizuj moda, jeśli autor ma nowszą wersję, albo zostaw go wyłączonego. Oryginalny plik nie został zmieniony.
e27 = Mod się nie pobrał.
    .why = Ten plik jest teraz niedostępny na GameBanana.
    .todo = Spróbuj później albo wybierz inny plik na stronie moda.
internal = W programie deadloader coś poszło nie tak.
    .why = To błąd w deadloader. To nie twoja wina.
    .todo = Spróbuj ponownie. Jeśli to się powtarza, zgłoś problem i dołącz wpis dziennika ze Szczegółów.

## Buttons named in the texts above

action-retry = Ponów
action-open-release-page = Otwórz stronę wydania

## Shared pieces

log-entry = Wpis dziennika { $id }
list-more = jeszcze { $count }

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } bajt
        [few] { $count } bajty
        [many] { $count } bajtów
       *[other] { $count } bajta
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
