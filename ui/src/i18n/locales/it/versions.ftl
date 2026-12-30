# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Quale variante attivare?
versions-lead-one =
    { $count ->
        [one] L’archivio contiene { $count } variante di { $name }. Cambiano le stesse cose, quindi nel gioco se ne vede solo una.
       *[other] L’archivio contiene { $count } varianti di { $name }. Cambiano le stesse cose, quindi nel gioco se ne vede solo una.
    }
versions-title-several = Che cosa attivare?
versions-lead-several = I file di { $name } cambiano le stesse cose. Dove si sovrappongono, si vede quello più in alto.
versions-note = Dove si sovrappongono, si vede quello più in alto.
versions-several = Attivane più di una insieme
versions-one = Tieni una sola variante
versions-turn-on = Attiva
versions-turn-on-files =
    { $count ->
        [one] Attiva { $count } file
       *[other] Attiva { $count } file
    }
versions-row =
    { $count ->
        [one] { $count } variante insieme
       *[other] { $count } varianti insieme
    }
versions-change-order = Nuovo ordine, dall’alto in basso: { $files }
versions-applied-order = { $name }: ordine delle varianti cambiato
