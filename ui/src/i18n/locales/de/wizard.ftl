# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Fortschritt der Einrichtung
wizard-caption-setup = Ersteinrichtung
wizard-caption-changed = Aktualisierter Hinweis
wizard-caption-catalog = Katalog einschalten
wizard-caption-review = Hinweis beim ersten Start
wizard-language = Sprache
wizard-step-welcome = Willkommen
wizard-step-risks = Risiken
wizard-step-network = Netzwerk
wizard-step-privacy = Datenschutz
wizard-step-updates = Updates
wizard-step-setup = Einrichtung
wizard-step-of = Schritt { $n } von 6
wizard-changed-of =
    { $count ->
        [one] 1 geänderter Schritt
       *[other] { $count } geänderte Schritte
    }
wizard-meta-changed = Geändert
wizard-meta-kept = Unverändert
wizard-back = Zurück
wizard-next = Weiter
wizard-finish = Einrichtung abschließen
wizard-continue = Weiter
wizard-close = Schließen
wizard-cancel = Abbrechen
wizard-to-catalog = Danach öffnet sich der Katalog.
wizard-to-library = Danach öffnet sich die Bibliothek (lokaler Modus).

# Step 1
wizard-s1-title = Willkommen bei deadloader
wizard-s1-lead = deadloader installiert Deadlock-Mods von GameBanana oder von deinem PC und zeigt dir jede Änderung, die es vornimmt.
wizard-f1a = Es legt Mod-Dateien in den Mod-Ordner und fügt drei Zeilen in
wizard-f1b = ein (die Spieldatei, die Deadlock sagt, dass es Mods laden soll).
wizard-f2 = „Zurücksetzen“ in den Einstellungen entfernt die Dateien und Zeilen von deadloader aus dem Spiel.
wizard-f3a = Alle Daten bleiben im Ordner
wizard-f3b = neben
wizard-f3c = .
wizard-f4 = deadloader steht in keiner Verbindung zu Valve oder GameBanana.
wizard-f5 = Freie Software unter der GPL-3, ohne jegliche Gewährleistung.
wizard-licence = Lizenz (GPL-3)
wizard-source = Quellcode

# Step 2
wizard-s2-title = Mods auf eigenes Risiko
wizard-r1 = Valve hat keine offiziellen Regeln für Mods in Deadlock. Ob du Mods nutzt, entscheidest du selbst – auf eigenes Risiko.
wizard-r2 = Spielupdates können Mods unbrauchbar machen. deadloader richtet sich nach einem Update wieder ein, aber eine Mod funktioniert vielleicht erst wieder, wenn ihr Autor sie aktualisiert.
wizard-r3 = Mods stammen von anderen Menschen und stehen unter deren eigenen Lizenzen. deadloader kann nicht für ihren Inhalt bürgen. Zu jeder Datei zeigt es das Virenscan-Ergebnis von GameBanana.
wizard-agree = Ich verstehe, dass deadloader Spieldateien ändert und dass ich Mods auf eigenes Risiko nutze.
wizard-agree-note = Damit bestätigst du die Schritte 1 und 2. Ohne dieses Häkchen geht es nicht weiter.
wizard-agree-error = Setze dieses Häkchen, um fortzufahren.
wizard-agree-reason = Setze zuerst das Häkchen.

# Step 3
wizard-s3-title = Netzwerk und GameBanana
wizard-s3-lead = Der Katalog nutzt die inoffizielle Schnittstelle von GameBanana. Er kontaktiert diese Hosts:
wizard-hosts = Hosts
wizard-host-api = Katalog und Mod-Seiten
wizard-host-images = Vorschaubilder und Galerie
wizard-host-files = Downloads
wizard-host-cache = Downloads (files.gamebanana.com leitet dorthin weiter)
wizard-host-new = Neu
wizard-s3-images = Bilder anderer Hosts in Mod-Beschreibungen lädt deadloader erst, wenn du den jeweiligen Host erlaubst. Jede Anfrage steht in der
wizard-s3-images-end = .
wizard-activity = Aktivität
wizard-s3-tos = Wer den Katalog nutzt, nutzt GameBanana: Es gelten deren Nutzungsbedingungen, und GameBanana setzt ein Mindestalter von 13 Jahren voraus.
wizard-tos = Nutzungsbedingungen von GameBanana
wizard-choice = Wie möchtest du starten?
wizard-use-catalog = Katalog nutzen
wizard-use-catalog-text = Mods von GameBanana durchsuchen und installieren. deadloader verbindet sich mit den Hosts oben.
wizard-local = Jetzt nicht (lokaler Modus)
wizard-local-text = deadloader geht nicht online, und du fügst Mods von deinem PC hinzu. Den Katalog kannst du später in den Einstellungen einschalten.
wizard-choice-error = Wähle eine der beiden Optionen.
wizard-choice-reason = Wähle zuerst eine Option.
wizard-last-time = Deine bisherige Wahl
wizard-changed-title = Was sich geändert hat ({ $date })
wizard-changed-foot = Die übrigen Schritte hast du am { $date } bestätigt. Sie haben sich nicht geändert.

# Step 4
wizard-s4-title = Deine Privatsphäre
wizard-p1 = Kein Konto und keine Telemetrie. deadloader sendet die Anfragen aus dem vorigen Schritt und dazu die Update-Prüfung, wenn du sie im nächsten Schritt einschaltest.
wizard-p1-local = Kein Konto und keine Telemetrie. Du hast den lokalen Modus gewählt, also geht deadloader nicht online.
wizard-p2a = Protokolle bleiben auf diesem PC, im Ordner
wizard-p2b = – sie verbergen deinen Windows-Benutzernamen:
wizard-p3 = Das Fenster nutzt Microsoft WebView2, das mit Windows kommt und von Windows aktualisiert wird. deadloader schaltet die Online-Funktionen von WebView2 ab.
wizard-p4 = Was deadloader tut, kannst du jederzeit nachlesen in der
wizard-p4-end = .

# Step 5
wizard-s5-title = Updates für deadloader
wizard-u1 = deadloader kann beim Start auf GitHub nachsehen, ob es eine neuere Version gibt.
wizard-updates-label = Beim Start auf GitHub nach neuen deadloader-Versionen suchen
wizard-updates-on = An
wizard-updates-off = Aus (Standard)
wizard-updates-na = Nicht verfügbar im lokalen Modus
wizard-u2a = Wenn an, stellt deadloader bei jedem Start eine Anfrage an
wizard-u2b = und sagt dir, ob es eine neue Version gibt.
wizard-u3 = Du aktualisierst von Hand: Lade die neue Version selbst von GitHub herunter. deadloader ersetzt seine eigenen Dateien nicht.
wizard-u4 = Im lokalen Modus nicht verfügbar, weil deadloader dann nicht online geht. Schalte den Katalog in den Einstellungen ein, um das zu nutzen.
wizard-u5 = Du kannst das später unter Einstellungen → Allgemein ändern.

# Step 6
wizard-s6-title = Einrichtung
wizard-s6-lead = deadloader hat nach Deadlock gesucht und einiges geprüft. Noch ist nichts verändert. Alles hier kannst du später in den Einstellungen ändern.
wizard-checking = Wird geprüft…
wizard-topic-game = Spiel
wizard-topic-exe = Speicherort von deadloader
wizard-topic-disk = Speicherplatz
wizard-topic-foreign = Mod-Ordner
wizard-topic-gameinfo = Spieldatei für Mods
wizard-game-found = Deadlock gefunden
wizard-game-chosen = Ordner gewählt
wizard-change = Ändern…
wizard-game-missing = Deadlock wurde nicht gefunden
wizard-game-missing-text = Steam oder Deadlock ist nicht installiert, oder der Spielordner wurde verschoben. Wähle den Spielordner jetzt oder später unter Einstellungen → Spiel.
wizard-browse = Durchsuchen…
wizard-browse-title = Spielordner wählen
wizard-help = Hilfe
wizard-help-a = In Steam: Rechtsklick auf Deadlock → Verwalten → Lokale Dateien durchsuchen. Wähle diesen Ordner. Er endet meist auf
wizard-help-b = .
wizard-exe-ok = An einem festen Ort
wizard-exe-downloads = deadloader liegt in deinem Download-Ordner
wizard-exe-desktop = deadloader liegt auf deinem Desktop
wizard-exe-warn-a = Die Daten liegen neben der exe, deshalb würde ein Aufräumen deine Bibliothek und Profile löschen. Schließe deadloader, verschiebe den ganzen Ordner an einen festen Ort, zum Beispiel
wizard-exe-warn-b = , und starte es dort neu.
wizard-open-folder = Ordner öffnen
wizard-opened = Im Explorer geöffnet
wizard-linked = Mods werden verknüpft und belegen keinen zusätzlichen Speicherplatz
wizard-linked-text = deadloader und Deadlock liegen auf demselben Laufwerk ({ $drive }).
wizard-copied = Mods werden kopiert
wizard-copied-text = deadloader liegt auf { $data } und Deadlock auf { $game }. Jeder aktivierte Mod belegt seinen Platz ein zweites Mal. Die Bibliothek markiert diese Mods als „Kopiert“.
wizard-learn-more = Mehr erfahren
wizard-drives-more = Eine Verknüpfung lässt das Spiel die Datei aus der Bibliothek nutzen, ohne zweite Kopie. Windows verknüpft Dateien nur auf demselben Laufwerk. Liegt deadloader ebenfalls auf { $game }, wird nichts kopiert.
wizard-foreign-none = Keine anderen Dateien im Mod-Ordner
wizard-foreign-none-text = Im Mod-Ordner liegen keine Dateien von anderen Programmen.
wizard-foreign-some =
    { $count ->
        [one] 1 andere Datei im Mod-Ordner
       *[other] { $count } andere Dateien im Mod-Ordner
    }
wizard-foreign-some-text = Vermutlich hat sie ein anderer Mod-Manager oder eine manuelle Installation hinzugefügt. deadloader lässt sie unverändert. Du kannst sie dir später in der Bibliothek ansehen.
wizard-show-files = Dateien zeigen
wizard-hide-files = Dateien ausblenden
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Wird eingerichtet
wizard-gi-setup-a = deadloader fügt beim ersten Anwenden von Mods drei Zeilen in
wizard-gi-setup-b = ein. Jetzt wird nichts verändert.
wizard-gi-ours = Bereits eingerichtet
wizard-gi-ours-text = Die Zeilen von deadloader sind schon vorhanden.
wizard-gi-foreign = Von einem anderen Programm geändert
wizard-gi-foreign-text = Die Datei entspricht nicht dem Original. Das macht oft Deadlock Mod Manager. deadloader überschreibt keine Änderungen anderer Programme und erklärt dir nach der Einrichtung, was zu tun ist.
wizard-what-is = Was ist das?
wizard-gi-more = ist eine Spieldatei, die Deadlock sagt, welche Ordner geladen werden. Meist hilft es, die Spieldateien in Steam überprüfen zu lassen. Danach fügt deadloader seine Zeilen ein.

# E1
wizard-nw-title = deadloader kann seine Daten nicht speichern.
wizard-nw-why-a = Windows lässt im Ordner mit
wizard-nw-why-b = keine Dateien speichern (zum Beispiel unter „Programme“).
wizard-nw-path = Ordner von deadloader
wizard-nw-do = Was du tun kannst
wizard-nw-s1 = Beende deadloader.
wizard-nw-s2a = Verschiebe den ganzen Ordner an einen Ort, an dem du Dateien speichern kannst, zum Beispiel
wizard-nw-s2b = . Nicht unter „Programme“.
wizard-nw-s3a = Starte
wizard-nw-s3b = am neuen Ort.
wizard-nw-why-folder = deadloader hält alles neben der exe. Nichts wird über deinen PC verstreut, und wer den Ordner löscht, entfernt deadloader vollständig.
wizard-nw-details = Details
wizard-nw-copy = Details kopieren
wizard-nw-copied = Kopiert
wizard-nw-no-log = Nicht im Protokoll gespeichert, weil deadloader dort keine Dateien speichern kann.
wizard-exit = Beenden
