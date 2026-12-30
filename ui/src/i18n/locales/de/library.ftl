# The Library (S4): header, states, list, mod details, overlaps (C1), deleting (D6).
library-title = Bibliothek
library-total =
    { $count ->
        [one] { $count } Mod
       *[other] { $count } Mods
    }, { $size } auf der Festplatte
library-loading = Bibliothek wird gelesen…
library-filter-all = Alle
library-filter-updates = Mit Update
library-filter-overlaps = Überdeckt
library-section-on = Im Profil { $name } eingeschaltet
library-section-on-hint = Je weiter oben ein Mod, desto mehr zählt er
library-section-off = Ausgeschaltet
library-section-off-hint = Nach Name
library-join = { $first }, { $next }
library-row-variant = Variante { $name }
library-covers = Überdeckt { $name }
library-covers-more = Überdeckt { $name } und { $more } weitere
library-covered = Überdeckt von { $name }
library-covered-more = Überdeckt von { $name } und { $more } weiteren
library-note-damaged = Dateien beschädigt
library-note-camera = Im Spiel kann die Kamera falsch sitzen
library-already-top = Er steht schon ganz oben
library-already-bottom = Er steht schon an letzter Stelle
library-profile-empty-title = Im Profil { $name } sind noch keine Mods
library-profile-empty-text = Schalte unten in der Liste etwas ein oder finde Neues im Katalog.
library-profile-empty-local = Schalte unten in der Liste etwas ein.
library-not-checked = Noch nicht nach Updates gesucht
library-checked-today = Updates geprüft heute um { $time }
library-checked-on = Updates geprüft am { $date }
library-add-disk = Von deinem PC hinzufügen
library-add-title = Mods von deinem PC hinzufügen
library-add-filter = Mod-Dateien
library-added =
    { $count ->
        [one] { $count } Mod zu deiner Bibliothek hinzugefügt
       *[other] { $count } Mods zu deiner Bibliothek hinzugefügt
    }
library-check = Nach Updates suchen
library-checking = Suche…
library-update-all = Alle aktualisieren
library-review = Ansehen
library-undo = Rückgängig
library-cancel = Abbrechen
library-missing-what = Deadlock wurde nicht gefunden
library-missing-why = Steam oder Deadlock ist vielleicht nicht installiert, oder der Spielordner wurde verschoben. Deine Bibliothek funktioniert weiter. Anwenden und Spielen sind wieder verfügbar, sobald der Spielordner gefunden ist.
library-choose-folder = Spielordner wählen
library-search-again = Erneut suchen
library-gameinfo-reset-title = Deadlock wurde aktualisiert. Mods sind aus
library-gameinfo-reset-text = Das Update hat die Mod-Zeilen aus gameinfo.gi entfernt. Deadlock startet ohne Mods, bis du „Jetzt beheben“ drückst.
library-gameinfo-fix-now = Jetzt beheben
library-pending = Ausstehende Änderungen
library-applying-what = Profil „{ $name }“ wird angewendet…
library-applying-why = Du kannst weiter stöbern. Spielen ist danach wieder verfügbar.
library-applying-step = Schritt { $done } von { $total }
library-applying-linked =
    { $count ->
        [one] { $count } Datei verknüpft
       *[other] { $count } Dateien verknüpft
    }
library-applying-copied =
    { $count ->
        [one] { $count } Datei kopiert
       *[other] { $count } Dateien kopiert
    }
library-applying-both =
    { $linked ->
        [one] { $linked } Datei verknüpft
       *[other] { $linked } Dateien verknüpft
    }, { $copied } kopiert
library-applying-left-seconds = Noch etwa { $seconds } s
library-applying-left-minutes = Noch etwa { $minutes } min { $seconds } s
library-show = Anzeigen
library-search = Mod suchen
library-search-clear = Suche leeren
library-reorder-hint = Umsortieren: Griff ziehen oder fokussieren und Leertaste drücken
library-toggle = { $name } aktiviert
library-toggle-missing = Deadlock wurde nicht gefunden. Wähle den Spielordner, um Änderungen anzuwenden
library-grip = { $name } verschieben, Position { $position } von { $total }
library-more = Weitere Aktionen für { $name }
library-live-picked = { $name } aufgenommen, Position { $position } von { $total }. ↑ ↓ verschieben, Leertaste ablegen, Esc abbrechen.
library-live-moved = { $name }, Position { $position } von { $total }.
library-live-moved-grabbed = { $name }, Position { $position } von { $total }. Leertaste ablegen, Esc abbrechen.
library-live-dropped = { $name } abgelegt auf Position { $position } von { $total }.
library-live-back = { $name } ist zurück auf Position { $position } von { $total }.
library-live-drag = Loslassen, um { $name } über { $above } abzulegen, auf Position { $position } von { $total }.
library-unknown-author = Unbekannter Autor
library-gamebanana = GameBanana
library-variants = Varianten
library-active = Aktiv
library-from = aus { $archive }
library-toast-enabled = { $name } aktiviert
library-toast-disabled = { $name } deaktiviert
library-toast-variant = { $name } auf { $variant } umgestellt
library-empty-title = Deine Bibliothek ist leer
library-empty-text = Installiere Mods aus dem Katalog oder füge .vpk-, .zip-, .7z- oder .rar-Dateien von deinem PC hinzu. Du kannst Dateien auch auf dieses Fenster ziehen.
library-empty-local-text = Im lokalen Modus ist der Katalog aus. Füge .vpk-, .zip-, .7z- oder .rar-Dateien von deinem PC hinzu oder zieh sie auf dieses Fenster.
library-browse = Katalog durchsuchen
library-no-match-title = Nichts gefunden
library-no-match-text = Versuche ein anderes Wort oder einen anderen Filter.

## Mod details
library-open-mod-page = Mod-Seite
library-close-details = Details schließen
library-is-on = Eingeschaltet
library-place = , an { $place }. Stelle
library-is-off = Ausgeschaltet
library-files-together = Sie ändern Verschiedenes und funktionieren deshalb zusammen.
library-delete-file = Diese Datei löschen
library-up-to-date = { $version }, noch nichts Neueres
library-others = Andere Mods
library-no-overlaps = Überschneidet sich mit keinem
library-show-overlaps = Überschneidungen zeigen
library-overlaps = Überschneidungen
library-close-overlaps = Überschneidungen schließen
library-no-overlaps-title = Keine Überschneidungen
library-move-top = Ganz nach oben
library-move-up = Nach oben
library-move-down = Nach unten
library-version = Version
library-no-version = Keine Version angegeben
library-imported = Von deinem PC hinzugefügt
library-newer-in-library = Eine neuere Version ist in der Bibliothek.
library-switch-to = Wechseln zu
library-delete-old = Alte Versionen löschen
library-older =
    { $count ->
        [one] { $count } ältere Version gespeichert · { $size }
       *[other] { $count } ältere Versionen gespeichert · { $size }
    }
library-files = Dateien dieses Mods
library-linked = Verknüpft · kein zusätzlicher Speicherplatz
library-copied = Kopiert · { $size } mehr Speicherplatz
library-not-in-game = Nicht im Spielordner
library-local-mod = Lokaler Mod
library-name = Name in deiner Bibliothek
library-rename = Umbenennen
library-link-label = GameBanana-Seite
library-link-hint = Füge die Adresse des Mods ein, damit er auf Updates geprüft wird.
library-link = Verknüpfen
library-link-done = Verknüpft: { $matched } von { $total } Dateien auf der Seite gefunden.
library-link-not-a-page = Das ist keine Mod-Seite von GameBanana. Füge eine Adresse wie gamebanana.com/mods/123456 ein.
library-link-removed = Dieser Mod ist nicht mehr auf GameBanana.
library-link-failed = Die Seite konnte nicht gelesen werden. Prüfe die Adresse und versuch es noch einmal.
library-imported-from = Importiert aus
library-delete-mod = Mod löschen
library-open-folder = Ordner öffnen

## Overlaps (C1)
library-conflicts-sub = Zwei aktivierte Mods ändern dieselben Spieldateien. Der weiter oben gewinnt.
library-wins = Gewinnt
library-loses = Verliert
library-off = Aus
library-in-use = Wird verwendet
library-conflict-text =
    { $count ->
        [one] Beide ändern { $count } Datei. Das Spiel verwendet die Version von { $winner }. Die Kopie von { $loser } wird nicht verwendet.
       *[other] Beide ändern { $count } Dateien. Das Spiel verwendet die Versionen von { $winner }. Die Kopien dieser Dateien von { $loser } werden nicht verwendet.
    }
library-conflict-off =
    { $count ->
        [one] Beide ändern { $count } Datei. { $off } ist aus, deshalb verwendet das Spiel die Version von { $other }.
       *[other] Beide ändern { $count } Dateien. { $off } ist aus, deshalb verwendet das Spiel die Versionen von { $other }.
    }
library-files-count =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }
library-show-more = { $count } weitere anzeigen
library-move-above = { $name } nach oben verschieben
library-disable = { $name } deaktivieren
library-pick-variant = Andere Variante wählen
library-no-variants = Keiner der Mods hat Varianten
library-done-wins = Erledigt. { $name } gewinnt jetzt
library-done-off = Erledigt. { $off } ist aus, und die Dateien von { $other } werden verwendet
library-identical = Identische Dateien (gleiche Prüfsumme) sind keine Konflikte und werden nicht aufgeführt.

## D6 Delete mod
library-d6-title = „{ $name }“ löschen?
library-d6-files-title = Dateien von „{ $name }“ löschen?
library-d6-what =
    { $count ->
        [one] { $count } Datei · { $size }.
       *[other] { $count } Dateien · { $size }.
    }
library-d6-profiles =
    { $count ->
        [one] Verwendet in { $count } Profil: { $names }. Er wird aus diesem Profil und aus dem Spielordner entfernt.
       *[other] Verwendet in { $count } Profilen: { $names }. Er wird aus ihnen und aus dem Spielordner entfernt.
    }
library-d6-no-profiles = Kein Profil verwendet ihn.
library-d6-where = Löschen
library-d6-permanently = Endgültig
library-d6-recycle-bin = In den Papierkorb
library-d6-permanent-hint = Die Dateien werden endgültig gelöscht. Das lässt sich nicht rückgängig machen.
library-d6-bin-hint = Du kannst ihn aus dem Windows-Papierkorb wiederherstellen.
library-d6-confirm = Mod löschen
library-d6-confirm-files = Dateien löschen
library-deleted = { $name } gelöscht
library-deleted-files =
    { $count ->
        [one] { $count } Datei von { $name } gelöscht
       *[other] { $count } Dateien von { $name } gelöscht
    }

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-camera = Kamera
library-camera-old-title = Alte Kamera
library-camera-old-text = Dieser Skin wurde vor dem Spiel-Update vom 16. Oktober 2026 erstellt. Mit ihm sitzt die Kamera im Helden und folgt ihm nicht mehr.
library-camera-old-hint = deadloader kann eine korrigierte Kopie erstellen. Sie belegt weitere { $size } auf dem Datenträger; die Originaldatei bleibt erhalten, und du kannst jederzeit zu ihr zurückkehren.
library-camera-repair = Kamera reparieren
library-camera-repaired-title = Kamera repariert
library-camera-repaired-text = deadloader hat eine korrigierte Kopie dieses Skins erstellt und verwendet sie. Die Originaldatei bleibt als ältere Version erhalten.
library-camera-use-original = Original verwenden
library-toast-camera-repaired = Kamera von { $name } repariert.
library-toast-camera-waits = Die reparierte Datei kommt ins Spiel, sobald du Deadlock schließt.
library-toast-camera-original = { $name } verwendet wieder die Originaldatei.
