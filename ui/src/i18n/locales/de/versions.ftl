# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Welche Variante aktivieren?
versions-lead-one =
    { $count ->
        [one] Das Archiv enthält { $count } Variante von { $name }. Sie ändern dasselbe, deshalb ist im Spiel nur eine zu sehen.
       *[other] Das Archiv enthält { $count } Varianten von { $name }. Sie ändern dasselbe, deshalb ist im Spiel nur eine zu sehen.
    }
versions-title-several = Was aktivieren?
versions-lead-several = Die Dateien von { $name } ändern dasselbe. Wo sie sich überschneiden, ist die obere zu sehen.
versions-note = Wo sie sich überschneiden, ist die obere zu sehen.
versions-several = Mehrere gleichzeitig aktivieren
versions-one = Nur eine Variante behalten
versions-turn-on = Aktivieren
versions-turn-on-files =
    { $count ->
        [one] { $count } Datei aktivieren
       *[other] { $count } Dateien aktivieren
    }
versions-row =
    { $count ->
        [one] { $count } Variante gleichzeitig
       *[other] { $count } Varianten gleichzeitig
    }
versions-change-order = Neue Reihenfolge von oben nach unten: { $files }
versions-applied-order = { $name }: Reihenfolge der Varianten geändert
