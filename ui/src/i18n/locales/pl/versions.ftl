# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Który wariant włączyć?
versions-lead-one =
    { $count ->
        [one] W archiwum jest { $count } wariant moda { $name }. Zmieniają to samo, więc w grze widać tylko jeden.
        [few] W archiwum są { $count } warianty moda { $name }. Zmieniają to samo, więc w grze widać tylko jeden.
        [many] W archiwum jest { $count } wariantów moda { $name }. Zmieniają to samo, więc w grze widać tylko jeden.
       *[other] W archiwum jest { $count } wariantu moda { $name }. Zmieniają to samo, więc w grze widać tylko jeden.
    }
versions-title-several = Co włączyć?
versions-lead-several = Pliki moda { $name } zmieniają to samo. Tam, gdzie się nakładają, widać ten, który jest wyżej.
versions-note = Tam, gdzie się nakładają, widać ten, który jest wyżej.
versions-several = Włącz kilka naraz
versions-one = Zostaw jeden wariant
versions-turn-on = Włącz
versions-turn-on-files =
    { $count ->
        [one] Włącz { $count } plik
        [few] Włącz { $count } pliki
        [many] Włącz { $count } plików
       *[other] Włącz { $count } pliku
    }
versions-row =
    { $count ->
        [one] { $count } wariant naraz
        [few] { $count } warianty naraz
        [many] { $count } wariantów naraz
       *[other] { $count } wariantu naraz
    }
versions-change-order = Nowa kolejność od góry: { $files }
versions-applied-order = { $name }: zmieniono kolejność wariantów
