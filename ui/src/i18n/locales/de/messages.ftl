## Notifications

n1 = Deadlock wurde aktualisiert. Mods sind wieder aktiv
    .why = Jedes Update des Spiels schaltet die Mods aus. deadloader hat sie wieder eingeschaltet.
n2 = { $name } installiert und aktiviert
n3 =
    { $count ->
        [one] { $count } Mod-Update verfügbar
       *[other] { $count } Mod-Updates verfügbar
    }
n4 = Deadlock läuft
    .why = Deine Änderungen werden übernommen, sobald du das Spiel schließt.
    .pending =
        { $count ->
            [one] { $count } Änderung ausstehend
           *[other] { $count } Änderungen ausstehend
        }
n5 =
    { $reason ->
        [completed] Eine unterbrochene Änderung wurde abgeschlossen
       *[undone] Eine unterbrochene Änderung wurde rückgängig gemacht. Dein Spielordner ist wie vorher
    }
n6 =
    { $count ->
        [one] { $count } Datei im Mod-Ordner wurde nicht von deadloader hinzugefügt
       *[other] { $count } Dateien im Mod-Ordner wurden nicht von deadloader hinzugefügt
    }
n7 =
    { $when ->
        [today] Offline. Du siehst den Katalog, der um { $saved } gespeichert wurde
       *[earlier] Offline. Du siehst den Katalog, der am { $saved } gespeichert wurde
    }
    .why = Downloads laufen weiter, sobald du wieder online bist.
n8 =
    { $count ->
        [one] Profil „{ $name }“ angewendet. { $count } Mod aktiviert
       *[other] Profil „{ $name }“ angewendet. { $count } Mods aktiviert
    }
n9 = deadloader { $version } ist verfügbar
n10 = Der lokale Modus ist an
    .why = Der Katalog ist aus und deadloader geht nicht online.
n11 = deadloader und Deadlock liegen auf verschiedenen Laufwerken, deshalb werden Mods kopiert
    .why = Das belegt { $size } mehr Speicherplatz.
n12 =
    { $count ->
        [one] Deadlock wurde geschlossen. { $count } Änderung übernommen
       *[other] Deadlock wurde geschlossen. { $count } Änderungen übernommen
    }

## Errors: what happened, why, what to do

e1 = deadloader kann seine Daten nicht speichern.
    .why =
        { $reason ->
            [access_denied] Windows erlaubt nicht, Dateien im Ordner mit deadloader.exe zu speichern, zum Beispiel unter „Programme“ (Program Files).
            [in_use] Ein anderes Programm, oft ein Virenschutz, hat eine Datei von deadloader geöffnet.
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] Schließe andere Programme und versuche es erneut.
           *[other] Verschiebe den Ordner von deadloader an einen Ort, an dem du Dateien speichern kannst, zum Beispiel D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam wurde nicht geöffnet.
       *[other] Deadlock wurde nicht gefunden.
    }
    .why =
        { $reason ->
            [steam] Vielleicht ist Steam auf diesem PC nicht installiert.
           *[other] Steam oder Deadlock ist nicht installiert, oder der Spielordner wurde verschoben.
        }
    .todo =
        { $reason ->
            [steam] Öffne Steam selbst und mach dort weiter.
           *[other] Wähle den Spielordner selbst aus.
        }
e3 = Ein anderes Programm hat die Spieldatei gameinfo.gi geändert.
    .why = Deine Mods laden erst wieder, wenn die Datei wiederhergestellt ist. Oft ändert Deadlock Mod Manager sie.
    .todo = Lass Steam die Spieldateien überprüfen. Den Rest macht deadloader.
e4 = Der Katalog lässt sich nicht anzeigen.
    .why = Deine Bibliothek und deine Profile funktionieren weiter.
    .todo = Suche nach einem deadloader-Update oder versuche es später erneut.
e5 = GameBanana hat gerade Probleme.
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader versucht es in { $retry_in_s } Sekunde erneut.
                   *[other] deadloader versucht es in { $retry_in_s } Sekunden erneut.
                }
           *[later] deadloader versucht es gleich erneut.
        }
e6 =
    { $reason ->
        [local_mode] Der lokale Modus ist an, deshalb geht deadloader nicht online.
        [download] Die Mod wurde nicht heruntergeladen.
       *[other] deadloader konnte keine Verbindung herstellen.
    }
    .todo =
        { $reason ->
            [local_mode] Schalte den Katalog in den Einstellungen ein, um Mods herunterzuladen.
           *[other] Prüfe deine Internetverbindung und versuche es erneut.
        }
e7 = Die heruntergeladene Datei ist beschädigt.
    .todo = Lade sie erneut herunter.
e8 =
    { $reason ->
        [not_a_vpk] Die Mod-Datei ist beschädigt.
       *[damaged] Das Archiv lässt sich nicht entpacken.
    }
    .why =
        { $reason ->
            [not_an_archive] Die Datei ist kein ZIP-, 7z- oder RAR-Archiv.
            [encrypted] Es ist mit einem Passwort geschützt.
            [unsupported] Archive dieser Art kann deadloader nicht öffnen.
            [not_a_vpk] deadloader kann { $entry } nicht lesen.
           *[damaged] Es ist anscheinend beschädigt.
        }
    .todo =
        { $reason ->
            [encrypted] Entpacke es selbst und füge die .vpk-Datei über „Von deinem PC hinzufügen“ hinzu.
            [unsupported] Entpacke es selbst und füge die .vpk-Datei über „Von deinem PC hinzufügen“ hinzu.
           *[damaged] Versuche eine andere Datei dieser Mod oder sag dem Autor Bescheid.
        }
e9 =
    { $reason ->
        [ratio] Dieses Archiv könnte gefährlich sein.
       *[other] Das Archiv ist zu groß.
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Entpackt wäre es { $unpacked } groß. Die Grenze liegt bei { $limit }.
                   *[no] Entpackt ist es größer als { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Es enthält { $found } Mod-Datei. Die Grenze liegt bei { $limit }.
                   *[other] Es enthält { $found } Mod-Dateien. Die Grenze liegt bei { $limit }.
                }
            [ratio] { $entry } ist so gepackt, wie es bei schädlichen Archiven oft vorkommt.
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] Versuche eine andere Datei dieser Mod.
            [ratio] Installiere es nur, wenn du seiner Herkunft vertraust. Erhöhe dann die Grenze unter Einstellungen → Erweitert.
           *[other] Wenn du ihm vertraust, erhöhe die Grenze unter Einstellungen → Downloads.
        }
e10 = Keine Mod-Dateien in diesem Archiv.
    .why =
        { $listing ->
            [files] Es enthält keine .vpk-Dateien, nur { $contents }.
           *[empty] Das Archiv ist leer.
        }
    .todo = Versuche eine andere Datei dieser Mod. deadloader installiert nur .vpk-Mod-Dateien.
e11 = deadloader kann dieses RAR-Archiv nicht entpacken.
    .todo = Installiere 7-Zip (kostenlos) und versuche es erneut. Die heruntergeladene Datei bleibt erhalten.
e12 = Nicht genug Speicherplatz.
    .why =
        { $reason ->
            [space] Benötigt werden { $needed }, frei sind nur { $available }.
           *[full] Der Datenträger ist voll.
        }
    .todo = Gib Speicherplatz frei oder lösche alte Mod-Versionen in der Bibliothek und versuche es dann erneut.
e13 = Änderungen können nicht übernommen werden, solange Deadlock läuft.
    .todo = Schließe Deadlock. deadloader übernimmt die Änderungen direkt danach.
e14 = Eine Mod-Datei in der Bibliothek fehlt oder ist beschädigt.
    .todo = Lösche die Mod und installiere sie erneut.
e15 = Der Link konnte nicht geöffnet werden.
    .why = In Windows ist kein Standardbrowser festgelegt.
    .todo = Kopiere den Link und öffne ihn selbst.
e16 =
    { $reason ->
        [bad_address] GameBanana hat eine Adresse genannt, die nicht funktioniert.
       *[not_listed]
            { $site ->
                [named] deadloader hat sich nicht mit der unbekannten Website { $host } verbunden.
               *[unnamed] deadloader hat sich nicht mit einer unbekannten Website verbunden.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Versuche es später erneut.
           *[not_listed] Wenn du ihr vertraust, erlaube sie unter Einstellungen → Erweitert.
        }
e17 = Das Profil konnte nicht importiert werden.
    .why =
        { $reason ->
            [newer] Es wurde mit einer neueren deadloader-Version erstellt.
            [unreadable] Die Datei kann nicht gelesen werden. Vielleicht wurde sie verschoben, gelöscht oder von einem anderen Programm geöffnet.
           *[not_a_profile] Die Datei ist kein deadloader-Profil.
        }
    .todo =
        { $reason ->
            [newer] Aktualisiere deadloader und importiere das Profil dann erneut.
            [unreadable] Prüfe, ob die Datei noch da ist und kein anderes Programm sie geöffnet hat, und versuche es dann erneut.
           *[not_a_profile] Prüfe, ob du die richtige Datei gewählt hast.
        }
e18 = Dateien im Spielordner konnten nicht geändert werden.
    .why =
        { $reason ->
            [access_denied] Windows hat den Zugriff auf den Spielordner verweigert.
            [in_use] Eine Datei wird von einem anderen Programm verwendet, etwa von einem Virenschutz oder einem anderen Mod-Manager.
           *[other] { "" }
        }
    .todo = Schließe andere Programme und versuche es erneut.
e19 = Das Bild konnte nicht geladen werden.
    .todo = Versuche es später erneut.
e20 = Zu viele Mods sind aktiviert.
    .why =
        { $free ->
            [one] Das Spiel kann noch { $free } Mod-Datei laden. Dieses Profil braucht { $wanted }.
           *[other] Das Spiel kann noch { $free } Mod-Dateien laden. Dieses Profil braucht { $wanted }.
        }
    .todo = Deaktiviere einige Mods oder wähle weniger Add-ons.
e21 = Ein Profil namens „{ $name }“ gibt es schon.
    .why = Groß- und Kleinschreibung zählen nicht, „Main“ und „main“ sind also derselbe Name.
    .todo = Wähle einen anderen Namen.
e22 = „{ $name }“ kann nicht als Profilname verwendet werden.
    .todo = Wähle einen anderen Namen, ohne Punkt am Ende und ohne \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader kann deine Einstellungen nicht lesen.
        [manifest] deadloader kann deine Bibliothek nicht lesen.
       *[other] deadloader kann seine Datei { $file } nicht lesen.
    }
    .why =
        { $reason ->
            [newer] Die Datei wurde von einer neueren Version von deadloader gespeichert.
           *[damaged] Die Datei { $file } ist beschädigt.
        }
    .todo =
        { $reason ->
            [newer] Aktualisiere deadloader.
           *[damaged]
                { $kind ->
                    [settings] Vorerst werden die Standardeinstellungen verwendet. Die Datei bleibt unverändert.
                    [manifest] Wenn im Ordner deadloader-data eine Datei manifest.json.bak liegt, schließe deadloader, lösche manifest.json und benenne die .bak-Datei in manifest.json um.
                   *[other] Wenn du eine Sicherung hast, stelle die Datei daraus wieder her.
                }
        }
e24 = Die Datei ist nicht mehr auf GameBanana.
    .why = Der Autor hat sie entfernt oder ersetzt.
    .todo = Öffne die Mod-Seite und wähle eine andere Datei, oder suche nach Updates für die Mod.
e25 = Bei GameBanana ist etwas schiefgelaufen.
    .todo = Versuche es später erneut. Wenn es weiter passiert, melde es auf der GitHub-Seite von deadloader.
e26 = Die Kamera dieses Skins konnte nicht repariert werden.
    .todo = Aktualisiere die Mod, falls es eine neuere Version gibt, oder lass sie ausgeschaltet. Die Originaldatei ist unverändert.
e27 = Die Mod wurde nicht heruntergeladen.
    .why = Diese Datei ist auf GameBanana gerade nicht verfügbar.
    .todo = Versuche es später erneut oder wähle eine andere Datei auf der Mod-Seite.
internal = In deadloader ist etwas schiefgelaufen.
    .todo = Versuche es erneut. Wenn es weiter passiert, melde es und füge den Protokolleintrag aus den Details bei.

## Buttons named in the texts above

action-retry = Erneut versuchen
action-open-release-page = Release-Seite öffnen

## Shared pieces

log-entry = Protokolleintrag { $id }
list-more = { $count } weitere

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } Byte
       *[other] { $count } Bytes
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
