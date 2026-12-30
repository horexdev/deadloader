# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Kterou variantu zapnout?
versions-lead-one =
    { $count ->
        [one] V archivu je { $count } varianta modu { $name }. Mění totéž, takže ve hře je vidět jen jedna.
        [few] V archivu jsou { $count } varianty modu { $name }. Mění totéž, takže ve hře je vidět jen jedna.
        [many] V archivu je { $count } varianty modu { $name }. Mění totéž, takže ve hře je vidět jen jedna.
       *[other] V archivu je { $count } variant modu { $name }. Mění totéž, takže ve hře je vidět jen jedna.
    }
versions-title-several = Co zapnout?
versions-lead-several = Soubory modu { $name } mění totéž. Kde se překrývají, je vidět ten výše.
versions-note = Kde se překrývají, je vidět ten výše.
versions-several = Zapnout několik najednou
versions-one = Ponechat jednu variantu
versions-turn-on = Zapnout
versions-turn-on-files =
    { $count ->
        [one] Zapnout { $count } soubor
        [few] Zapnout { $count } soubory
        [many] Zapnout { $count } souboru
       *[other] Zapnout { $count } souborů
    }
versions-row =
    { $count ->
        [one] { $count } varianta najednou
        [few] { $count } varianty najednou
        [many] { $count } varianty najednou
       *[other] { $count } variant najednou
    }
versions-change-order = Nové pořadí shora dolů: { $files }
versions-applied-order = { $name }: změněno pořadí variant
