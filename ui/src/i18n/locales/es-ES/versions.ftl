# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = ¿Qué variante quieres activar?
versions-lead-one =
    { $count ->
        [one] El archivo comprimido tiene { $count } variante de { $name }. Cambian lo mismo, así que en el juego solo se ve una.
       *[other] El archivo comprimido tiene { $count } variantes de { $name }. Cambian lo mismo, así que en el juego solo se ve una.
    }
versions-title-several = ¿Qué quieres activar?
versions-lead-several = Los archivos de { $name } cambian lo mismo. Donde se superponen, se ve el que está más arriba.
versions-note = Donde se superponen, se ve el que está más arriba.
versions-several = Activar varias a la vez
versions-one = Dejar una sola variante
versions-turn-on = Activar
versions-turn-on-files =
    { $count ->
        [one] Activar { $count } archivo
       *[other] Activar { $count } archivos
    }
versions-row =
    { $count ->
        [one] { $count } variante a la vez
       *[other] { $count } variantes a la vez
    }
versions-change-order = Nuevo orden, de arriba abajo: { $files }
versions-applied-order = { $name }: ha cambiado el orden de las variantes
