## Notifications

n1 = Deadlock wurde aktualisiert. Mods sind wieder aktiv
    .why = Das Update hat die Mod-Zeilen aus gameinfo.gi entfernt. deadloader hat sie wieder eingefügt.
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
           *[other] Windows konnte keine Dateien im Ordner mit deadloader.exe speichern.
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
            [steam] Steam ist nicht installiert, oder Windows weiß nicht, wie Steam-Links geöffnet werden.
           *[other] Steam oder Deadlock ist nicht installiert, oder der Spielordner wurde verschoben.
        }
    .todo =
        { $reason ->
            [steam] Öffne Steam selbst und mach dort weiter.
           *[other] Wähle den Spielordner selbst aus.
        }
e3 = Ein anderes Programm hat gameinfo.gi geändert.
    .why = Die Datei entspricht nicht dem Original. Das macht oft Deadlock Mod Manager. deadloader überschreibt keine Änderungen anderer Programme.
    .todo = Lass Steam die Spieldateien überprüfen. Danach ergänzt deadloader seine Zeilen.
e4 = Der Katalog ist nicht verfügbar.
    .why = GameBanana hat geändert, wie sein Katalog funktioniert, und diese Version von deadloader kann ihn nicht lesen. Deine Bibliothek und deine Profile funktionieren weiter.
    .todo = Suche nach einem deadloader-Update oder versuche es später erneut.
e5 = GameBanana ist ausgelastet.
    .why =
        { $reason ->
            [rate_limited] Zu viele Anfragen in kurzer Zeit.
            [server] Der Server von GameBanana hat einen Fehler gemeldet.
            [not_working] GameBanana funktioniert gerade nicht richtig.
           *[other] Zu viele Anfragen oder ein Serverfehler.
        }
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
        [gave_up] Die Mod wurde nicht heruntergeladen.
       *[other] Download fehlgeschlagen.
    }
    .why =
        { $reason ->
            [local_mode] Der lokale Modus ist an und deadloader geht nicht online.
            [dns] Die Adresse des Download-Servers wurde nicht gefunden.
            [connect] deadloader konnte keine Verbindung zum Download-Server herstellen.
            [tls] Eine sichere Verbindung zum Download-Server konnte nicht aufgebaut werden.
            [timeout] Der Server hat zu lange nicht geantwortet.
            [connection_lost] Die Verbindung wurde unterbrochen.
            [http_status] Der Server hat mit einem Fehler geantwortet (HTTP { $status }).
            [gave_up] { "" }
           *[other] Der Download wurde unterbrochen.
        }
    .todo =
        { $reason ->
            [local_mode] Schalte den Katalog in den Einstellungen ein, um Mods herunterzuladen.
            [gave_up] Prüfe deine Internetverbindung und versuche es erneut.
           *[other] Er läuft dort weiter, wo er angehalten hat.
        }
e7 = Die heruntergeladene Datei ist beschädigt.
    .why =
        { $reason ->
            [size] Ihre Größe stimmt nicht mit der von GameBanana überein.
           *[checksum] Ihre Prüfsumme stimmt nicht mit der von GameBanana überein.
        }
    .todo = Lade sie erneut herunter.
e8 = Das Archiv kann nicht entpackt werden.
    .why =
        { $reason ->
            [not_an_archive] Die Datei ist kein ZIP-, 7z- oder RAR-Archiv. Vielleicht ist der Download unvollständig.
            [damaged] Das Archiv ist beschädigt.
            [encrypted] Das Archiv ist mit einem Passwort geschützt.
            [unsupported] Es verwendet eine Kompressionsmethode, die deadloader nicht lesen kann.
            [not_a_vpk] { $entry } ist keine gültige .vpk-Datei.
           *[other] Es ist beschädigt oder hat ein nicht unterstütztes Format.
        }
    .todo = Versuche eine andere Datei dieses Mods oder melde das Problem dem Autor.
e9 = Das Archiv ist zu groß, um es sicher zu entpacken.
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
            [ratio] { $entry } ist mehr als { $limit }-fach komprimiert, was typisch für ein schädliches Archiv ist.
            [memory] Zum Entpacken braucht es { $needed } Arbeitsspeicher. Die Grenze liegt bei { $limit }.
           *[other] Es überschreitet eine der Sicherheitsgrenzen für Archive.
        }
    .todo =
        { $reason ->
            [memory] Versuche eine andere Datei dieses Mods.
            [ratio] Installiere es nur, wenn du seiner Herkunft vertraust. Erhöhe dann die Grenze unter Einstellungen → Erweitert.
           *[other] Wenn du ihm vertraust, erhöhe die Grenze unter Einstellungen → Downloads.
        }
e10 = Keine Mod-Dateien in diesem Archiv.
    .why =
        { $listing ->
            [files] Es enthält keine .vpk-Dateien, nur { $contents }.
           *[empty] Das Archiv ist leer.
        }
    .todo = Versuche eine andere Datei dieses Mods. deadloader installiert nur .vpk-Mod-Dateien.
e11 = RAR-Archive lassen sich auf diesem PC nicht entpacken.
    .why = Das in Windows eingebaute Werkzeug kann dieses RAR nicht lesen, und weder 7-Zip noch WinRAR wurde gefunden.
    .todo = Installiere 7-Zip (kostenlos) und versuche es erneut. Die heruntergeladene Datei bleibt erhalten.
e12 = Nicht genug Speicherplatz.
    .why =
        { $reason ->
            [space] Benötigt werden { $needed }, frei sind nur { $available }.
           *[full] Der Datenträger ist voll.
        }
    .todo = Gib Speicherplatz frei oder lösche alte Mod-Versionen in der Bibliothek und versuche es dann erneut.
e13 = Änderungen können nicht übernommen werden, solange Deadlock läuft.
    .why = Windows sperrt die Dateien des Spiels, während es läuft.
    .todo = Schließe Deadlock. deadloader übernimmt die Änderungen direkt danach.
e14 = Eine Mod-Datei in der Bibliothek fehlt oder ist beschädigt.
    .why = Sie wurde außerhalb von deadloader geändert oder gelöscht.
    .todo = Lösche den Mod und installiere ihn erneut.
e15 = Der Link konnte nicht geöffnet werden.
    .why = In Windows ist kein Standardbrowser festgelegt.
    .todo = Kopiere den Link und öffne ihn selbst.
e16 = Anfrage blockiert.
    .why =
        { $reason ->
            [not_https] Der Server hat auf eine Adresse ohne HTTPS umgeleitet. Solchen Umleitungen folgt deadloader nicht.
            [bad_redirect] Der Server hat eine Umleitung gesendet, der deadloader nicht folgen kann.
            [too_many_redirects] Der Server hat zu oft umgeleitet.
           *[not_listed] { $host } steht nicht auf der Liste der erlaubten Hosts, deshalb hat deadloader keine Verbindung dorthin aufgebaut.
        }
    .todo =
        { $reason ->
            [not_listed] Wenn du diesem Host vertraust, erlaube ihn unter Einstellungen → Erweitert. Sonst kannst du das ignorieren.
           *[not_https] Versuche es später erneut.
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
           *[other] Windows konnte die Dateien nicht ändern.
        }
    .todo = Schließe andere Programme und versuche es erneut.
e19 = Das Bild konnte nicht geladen werden.
    .why =
        { $reason ->
            [no_response] Der Host hat nicht geantwortet.
            [not_an_image] Die Datei ist kein Bild.
            [too_large] Das Bild ist zu groß.
           *[other] Der Host hat kein verwendbares Bild gesendet.
        }
    .todo = Der Platzhalter bleibt. Du kannst es erneut versuchen.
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
    .why = Windows erlaubt ihn nicht als Dateinamen. Beispiele: CON, ein Punkt am Ende oder eines der Zeichen \ / : * ? " < > |.
    .todo = Wähle einen anderen Namen.
e23 = deadloader kann seine Datei { $file } nicht lesen.
    .why =
        { $reason ->
            [damaged_at] Die Datei ist beschädigt (Zeile { $line }, Spalte { $column }).
            [damaged] Die Datei ist beschädigt.
            [newer] Sie wurde mit einer neueren deadloader-Version erstellt.
           *[invalid] Ihr Inhalt entspricht nicht dem, was deadloader erwartet.
        }
    .todo =
        { $kind ->
            [settings] Vorerst werden die Standardeinstellungen verwendet. Die Datei bleibt unverändert.
            [manifest] Stelle manifest.json.bak wieder her oder aktualisiere deadloader.
           *[other] Stelle die Datei aus einer Sicherung wieder her oder aktualisiere deadloader.
        }
e24 = Die Datei ist nicht mehr auf GameBanana.
    .why = Der Autor hat sie entfernt oder ersetzt.
    .todo = Öffne die Mod-Seite und wähle eine andere Datei, oder suche nach Updates für die Mod.
e25 = GameBanana hat die Anfrage abgelehnt.
    .why = Der Server hat mit Code { $status } geantwortet. Das ist meist nur vorübergehend.
    .todo = Versuche es später erneut. Wenn es weiter passiert, melde es auf der GitHub-Seite von deadloader.
e26 = Die Kamera dieses Skins konnte nicht repariert werden.
    .why =
        { $reason ->
            [unsupported] Sein Heldenmodell ist so gespeichert, dass deadloader es nicht umschreiben kann. Es wurde nichts geändert.
            [nothing] deadloader hat in der Datei kein Heldenmodell mit der alten Kamera gefunden.
            [unreadable] Die Datei in der Bibliothek konnte nicht gelesen werden.
           *[not_repaired] Die korrigierte Kopie hatte weiterhin die alte Kamera, deshalb hat deadloader sie verworfen.
        }
    .todo = Aktualisiere die Mod, falls es eine neuere Version gibt, oder lass sie ausgeschaltet. Die Originaldatei wurde nicht verändert.
e27 = Die Mod wurde nicht heruntergeladen.
    .why = Diese Datei ist auf GameBanana gerade nicht verfügbar.
    .todo = Versuche es später erneut oder wähle eine andere Datei auf der Mod-Seite.
internal = In deadloader ist etwas schiefgelaufen.
    .why = Das ist ein Fehler in deadloader. Du hast nichts falsch gemacht.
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
