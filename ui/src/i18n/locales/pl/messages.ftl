## Notifications

n1 = Deadlock został zaktualizowany. Mody znów są włączone
    .why = Każda aktualizacja gry wyłącza mody. deadloader włączył je ponownie.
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
           *[other] { "" }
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
            [steam] Możliwe, że Steam nie jest zainstalowany na tym komputerze.
           *[other] Steam lub Deadlock nie są zainstalowane albo folder gry został przeniesiony.
        }
    .todo =
        { $reason ->
            [steam] Otwórz Steama samodzielnie i kontynuuj tam.
           *[other] Wybierz folder gry samodzielnie.
        }
e3 = Inny program zmienił plik gry gameinfo.gi.
    .why = Mody nie będą się wczytywać, dopóki plik nie wróci do poprzedniego stanu. Często zmienia go Deadlock Mod Manager.
    .todo = Zweryfikuj spójność plików gry w Steam. Resztą zajmie się deadloader.
e4 = Nie można pokazać katalogu.
    .why = Biblioteka i profile nadal działają.
    .todo = Sprawdź, czy jest aktualizacja programu deadloader, albo spróbuj ponownie później.
e5 = GameBanana ma teraz problemy.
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
        [local_mode] Tryb lokalny jest włączony, więc deadloader nie łączy się z internetem.
        [download] Mod się nie pobrał.
       *[other] deadloader nie mógł się połączyć.
    }
    .todo =
        { $reason ->
            [local_mode] Włącz katalog w Ustawieniach, aby pobierać mody.
           *[other] Sprawdź połączenie z internetem i spróbuj ponownie.
        }
e7 = Pobrany plik jest uszkodzony.
    .todo = Pobierz go ponownie.
e8 =
    { $reason ->
        [not_a_vpk] Plik moda jest uszkodzony.
       *[damaged] Nie można rozpakować archiwum.
    }
    .why =
        { $reason ->
            [not_an_archive] Plik nie jest archiwum ZIP, 7z ani RAR.
            [encrypted] Jest chronione hasłem.
            [unsupported] deadloader nie potrafi otwierać archiwów tego rodzaju.
            [not_a_vpk] deadloader nie może odczytać pliku { $entry }.
           *[damaged] Wygląda na uszkodzone.
        }
    .todo =
        { $reason ->
            [encrypted] Rozpakuj je samodzielnie i dodaj plik .vpk przez „Dodaj z komputera”.
            [unsupported] Rozpakuj je samodzielnie i dodaj plik .vpk przez „Dodaj z komputera”.
           *[damaged] Spróbuj innego pliku tego moda albo daj znać jego autorowi.
        }
e9 =
    { $reason ->
        [ratio] To archiwum może być niebezpieczne.
       *[other] Archiwum jest za duże.
    }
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
            [ratio] { $entry } jest spakowany tak, jak często pakuje się złośliwe archiwa.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader nie może rozpakować tego archiwum RAR.
    .todo = Zainstaluj 7-Zip (jest darmowy) i spróbuj ponownie. Pobrany plik zostanie zachowany.
e12 = Za mało miejsca na dysku.
    .why =
        { $reason ->
            [space] Potrzeba { $needed }, a wolne jest tylko { $available }.
           *[full] Dysk jest pełny.
        }
    .todo = Zwolnij trochę miejsca albo usuń stare wersje modów w bibliotece, a potem spróbuj ponownie.
e13 = Nie można zastosować zmian, gdy Deadlock jest uruchomiony.
    .todo = Zamknij Deadlock. deadloader zastosuje zmiany zaraz potem.
e14 = W bibliotece brakuje pliku moda lub jest on uszkodzony.
    .todo = Usuń moda i zainstaluj go ponownie.
e15 = Nie udało się otworzyć linku.
    .why = W systemie Windows nie ustawiono domyślnej przeglądarki.
    .todo = Skopiuj link i otwórz go samodzielnie.
e16 =
    { $reason ->
        [bad_address] GameBanana podało adres, który nie działa.
       *[not_listed]
            { $site ->
                [named] deadloader nie połączył się z nieznaną stroną { $host }.
               *[unnamed] deadloader nie połączył się z nieznaną stroną.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Spróbuj ponownie później.
           *[not_listed] Jeśli jej ufasz, zezwól na nią w sekcji Ustawienia → Zaawansowane.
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
           *[other] { "" }
        }
    .todo = Zamknij inne programy i spróbuj ponownie.
e19 = Nie udało się wczytać obrazu.
    .todo = Spróbuj ponownie później.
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
    .todo = Wybierz inną nazwę, bez kropki na końcu i bez znaków \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader nie może odczytać twoich ustawień.
        [manifest] deadloader nie może odczytać twojej biblioteki.
       *[other] deadloader nie może odczytać swojego pliku { $file }.
    }
    .why =
        { $reason ->
            [newer] Plik zapisała nowsza wersja programu deadloader.
           *[damaged] Plik { $file } jest uszkodzony.
        }
    .todo =
        { $reason ->
            [newer] Zaktualizuj deadloader.
           *[damaged]
                { $kind ->
                    [settings] Na razie używane są ustawienia domyślne. Plik pozostaje bez zmian.
                    [manifest] Jeśli w folderze deadloader-data jest plik manifest.json.bak, zamknij deadloader, usuń manifest.json i zmień nazwę pliku .bak na manifest.json.
                   *[other] Jeśli masz kopię zapasową, przywróć z niej plik.
                }
        }
e24 = Tego pliku nie ma już na GameBanana.
    .why = Autor go usunął lub zastąpił.
    .todo = Otwórz stronę moda, aby wybrać inny plik, albo sprawdź, czy mod ma aktualizację.
e25 = Coś poszło nie tak po stronie GameBanana.
    .todo = Spróbuj ponownie później. Jeśli to się powtarza, zgłoś to na stronie programu deadloader w serwisie GitHub.
e26 = Nie udało się naprawić kamery tej skórki.
    .todo = Zaktualizuj moda, jeśli jest nowsza wersja, albo zostaw go wyłączonego. Oryginalny plik się nie zmienił.
e27 = Mod się nie pobrał.
    .why = Ten plik jest teraz niedostępny na GameBanana.
    .todo = Spróbuj później albo wybierz inny plik na stronie moda.
internal = W programie deadloader coś poszło nie tak.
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
