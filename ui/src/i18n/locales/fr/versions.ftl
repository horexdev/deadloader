# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Quelle variante activer ?
versions-lead-one =
    { $count ->
        [one] L’archive contient { $count } variante de { $name }. Elles modifient les mêmes choses, donc une seule est visible en jeu.
       *[other] L’archive contient { $count } variantes de { $name }. Elles modifient les mêmes choses, donc une seule est visible en jeu.
    }
versions-title-several = Que voulez-vous activer ?
versions-lead-several = Les fichiers de { $name } modifient les mêmes choses. Là où ils se recouvrent, celui du dessus est visible.
versions-note = Là où ils se recouvrent, celui du dessus est visible.
versions-several = En activer plusieurs à la fois
versions-one = Garder une seule variante
versions-turn-on = Activer
versions-turn-on-files =
    { $count ->
        [one] Activer { $count } fichier
       *[other] Activer { $count } fichiers
    }
versions-row =
    { $count ->
        [one] { $count } variante à la fois
       *[other] { $count } variantes à la fois
    }
versions-change-order = Nouvel ordre, de haut en bas : { $files }
versions-applied-order = { $name } : ordre des variantes modifié
