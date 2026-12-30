# The Library's pending changes (S9), foreign files (F9, D11), gameinfo.gi (D10) and updates (D5).
library-close = Zamknij
library-apply = Zastosuj
library-apply-profile = Zastosuj { $name }
library-discard-all = Odrzuć wszystkie
library-discarded = Odrzucono zmiany
library-bring-back = Przywróć
library-keep = Zostaw { $name }
library-keep-applied = Zostaw zastosowane zmiany
library-undo-this = Cofnij tę zmianę
library-undo-all = Cofnij wszystkie
library-close-to-apply = Zamknij Deadlock, aby zastosować zmiany
library-play-applies = Graj też go zastosuje
library-applied-title = Zmiany zastosowane
library-nothing-pending = Nic nie oczekuje
library-all-in-game = Wszystko z profilu { $name } jest już w grze.
library-running-sub = Deadlock jest uruchomiony, więc Windows blokuje jego pliki. Te zmiany zostaną zastosowane, gdy zamkniesz grę.
library-waiting-sub = Tych zmian nie ma jeszcze w folderze gry. Zastosuj je teraz albo naciśnij Graj.
library-switch-sub = Zmiana profilu zmienia naraz wiele plików, więc czeka na ciebie. Zastosuj ją tutaj albo naciśnij Graj, aby ją zastosować i uruchomić grę.
library-applied-sub = Deadlock został zamknięty o { $time } i zmiany wprowadzone w trakcie gry ({ $count }) zostały zastosowane. Możesz je cofnąć do następnej zmiany.
library-undoing-sub = Cofnięto zmiany zastosowane o { $time } ({ $count }), a Deadlock znów działa. Cofnięcie zostanie zastosowane, gdy zamkniesz grę.
library-group-enable = Włącz · { $count }
library-group-disable = Wyłącz · { $count }
library-group-order = Kolejność · { $count }
library-group-variant = Wariant · { $count }
library-group-version = Wersja · { $count }
library-group-switch = Zmiana profilu · { $count }
library-group-undo = Cofnięcie zmian zastosowanych o { $time } ({ $count })
library-change-on = Wył. → wł.
library-change-off = Wł. → wył.
library-change-above = Przeniesiony nad { $name }
library-change-above-wins = Przeniesiony nad { $name } i teraz wygrywa ich konflikt
library-change-below = Przeniesiony pod { $name }
library-switch-what-happens = Włączy się modów: { $on } · wyłączy się: { $off }
library-what-happens = Co się stanie w folderze gry
library-folder-summary = Dodanych plików: { $added } · usuniętych: { $removed } · przenumerowanych: { $renumbered }

## Foreign files
library-foreign-title = Inne pliki w folderze modów
library-foreign-note = deadloader ich nie dodał i zostawia je w spokoju, chyba że zdecydujesz inaczej.
library-collapse = Zwiń
library-expand = Rozwiń
library-take = Dodaj do biblioteki
library-leave = Zostaw bez zmian
library-left = Zostawiono bez zmian
library-foreign-open = Otwórz folder z { $name }
library-foreign-vpk = VPK, plików: { $count }
library-foreign-vpk-hero = VPK, plików: { $count }, wygląda na skórkę dla { $hero }
library-foreign-unreadable = Plik moda, którego deadloader nie może odczytać
library-foreign-replaced = Plik, który zastąpił plik dodany przez deadloader
library-foreign-dmm = Plik ustawień Deadlock Mod Manager
library-foreign-other = Plik, który nie jest modem
library-foreign-folder = Folder, plików: { $count }, bez modów
library-foreign-meta = { $size } · dodano { $date }
library-taken = { $name } jest teraz w twojej bibliotece

## D11
library-d11-title = Dodać { $name } do twojej biblioteki?
library-d11-lead = deadloader:
library-d11-step-copy = skopiuje go do biblioteki jako mod lokalny ({ $size }),
library-d11-step-replace = zastąpi plik w folderze gry własną połączoną kopią,
library-d11-step-enable = włączy go w profilu { $profile } na końcu listy.
library-d11-name = Nazwa w bibliotece
library-d11-hint = Biblioteka przechowuje dokładną kopię oryginalnego pliku.
library-d11-suggested = { $file } (skórka { $hero })

## D10
library-d10-title = Inny program zmienił plik gameinfo.gi
library-d10-what = Inny program, często Deadlock Mod Manager, zmienił plik gameinfo.gi. deadloader nie nadpisuje zmian innych programów, więc twoje mody nie wczytają się, dopóki plik nie zostanie przywrócony.
library-d10-do = Pozwól Steam przywrócić oryginalny plik (Weryfikuj pliki gry). Potem deadloader doda swoje wiersze i da ci znać.
library-d10-diff = Pokaż różnice
library-d10-expected = Oczekiwane (oryginał + wiersze deadloadera)
library-d10-found = Teraz w pliku
library-d10-diff-note = Wyróżnione: wiersze dodawane przez deadloader i wiersze dodane przez inny program.
library-d10-help = Co to za plik?
library-d10-help-text = gameinfo.gi mówi grze Deadlock, które foldery ładować. Menedżery modów dodają kilka wierszy, aby gra ładowała mody z folderu modów. Aktualizacje gry resetują plik. deadloader naprawia to sam, gdy plik jest oryginalny.
library-d10-wait-title = Steam weryfikuje pliki gry Deadlock
library-d10-wait-text = Gdy Steam skończy, wróć do deadloader. Sam ponownie sprawdzi plik. Możesz też sprawdzić teraz.
library-d10-fixed = gameinfo.gi jest skonfigurowany. Mody znów się ładują
library-d10-fixed-text = Steam przywrócił oryginalny plik, a deadloader dodał swoje wiersze. Szczegóły w Aktywność → Pliki.
library-open-file = Otwórz plik
library-not-now = Nie teraz
library-verify-steam = Zweryfikuj pliki gry w Steam
library-check-again = Sprawdź ponownie
library-show-differences = Pokaż różnice

## D5
library-update = Aktualizuj
library-update-on-gb = Na GameBanana jest nowsza wersja.
library-later = Później
library-d5-title = Zaktualizować { $name }?
library-d5-installed = Zainstalowana
library-d5-new = Nowa na GameBanana
library-d5-downloaded = Pobrana
library-d5-arrived = W bibliotece, jeszcze nieaktywna
library-d5-new-meta = Zaktualizowana { $date } · { $size } do pobrania
library-d5-download = { $size } do pobrania
library-d5-changed = Nowa wersja ma inny zestaw plików. deadloader dopasował je tak:
library-d5-same = Te pliki zostaną zastąpione nowymi wersjami:
library-d5-map-text = deadloader nie mógł ustalić dla każdego pliku, który nowy go zastępuje. Wybierz nowy plik dla każdego albo zostaw stary.
library-d5-map-label = Dopasowanie plików
library-d5-col-old = Zainstalowany plik
library-d5-col-new = Nowy plik
library-d5-pick = Nowy plik dla { $file }
library-d5-choose = Wybierz…
library-d5-keep = Zostaw stary plik
library-d5-tag-replaces = Zastępuje
library-d5-tag-same = Ta sama nazwa
library-d5-tag-new = Nowy · na stronie moda
library-d5-profiles = { $new } stanie się aktywna w każdym profilu, który używa { $old }. { $old } zostaje w bibliotece, więc możesz do niej wrócić w szczegółach moda.
library-d5-install = Zainstaluj aktualizację
library-d5-confirm-map = Użyj tych plików
library-update-downloading = Pobieranie aktualizacji { $name }. Zostanie zainstalowana po pobraniu.
library-updated = Zaktualizowano { $name }
library-updated-text = Aktywny w każdym profilu, który używał starej wersji. Stara wersja zostaje i możesz do niej wrócić w szczegółach moda.
library-update-already = Ta aktualizacja jest już zainstalowana

## N12: the changes applied when Deadlock was closed, each in a few words
library-n12-on = { $name }: włączono
library-n12-off = { $name }: wyłączono
library-n12-above = { $name }: przeniesiony nad { $other }
library-n12-below = { $name }: przeniesiony pod { $other }
library-n12-switched = { $name }: przełączono na { $to }
library-n12-files = { $name }: zmieniono pliki

## S9: the file list of a pending apply
library-show-file-list = Pokaż listę plików
library-hide-file-list = Ukryj listę plików
library-file-list = Pliki w folderze gry
library-files-added = Dodane · { $count }
library-files-removed = Usunięte · { $count }
library-files-renumbered = Przenumerowane · { $count }
