# The Library (S4): header, states, list, mod details, overlaps (C1), deleting (D6).
library-title = Bibliothèque
library-total =
    { $count ->
        [one] { $count } mod
       *[other] { $count } mods
    }, { $size } sur le disque
library-loading = Lecture de votre bibliothèque…
library-filter-all = Tous
library-filter-updates = Avec mise à jour
library-filter-overlaps = Superposés
library-section-on = Activés dans le profil { $name }
library-section-on-hint = Plus un mod est haut, plus il compte
library-section-off = Désactivés
library-section-off-hint = Par nom
library-join = { $first }, { $next }
library-row-variant = variante { $name }
library-covers = Recouvre { $name }
library-covers-more = Recouvre { $name } et { $more } de plus
library-covered = Recouvert par { $name }
library-covered-more = Recouvert par { $name } et { $more } de plus
library-note-damaged = Fichiers endommagés
library-note-camera = La caméra peut se dérégler en jeu
library-already-top = Il est déjà tout en haut
library-already-bottom = Il est déjà le dernier
library-profile-empty-title = Pas encore de mods dans le profil { $name }
library-profile-empty-text = Activez quelque chose dans la liste ci-dessous, ou trouvez du nouveau dans le catalogue.
library-profile-empty-local = Activez quelque chose dans la liste ci-dessous.
library-not-checked = Mises à jour pas encore vérifiées
library-checked-today = Mises à jour vérifiées aujourd’hui à { $time }
library-checked-on = Mises à jour vérifiées le { $date }
library-add-disk = Ajouter depuis votre PC
library-add-title = Ajouter des mods depuis votre PC
library-add-filter = Fichiers de mod
library-added =
    { $count ->
        [one] { $count } mod ajouté à votre bibliothèque
       *[other] { $count } mods ajoutés à votre bibliothèque
    }
library-check = Rechercher des mises à jour
library-checking = Recherche…
library-update-all = Tout mettre à jour
library-review = Voir
library-undo = Annuler
library-cancel = Annuler
library-missing-what = Deadlock est introuvable
library-missing-why = Steam ou Deadlock n’est peut-être pas installé, ou le dossier du jeu a été déplacé. Votre bibliothèque fonctionne toujours. Appliquer et Jouer reviennent dès que le dossier du jeu est trouvé.
library-choose-folder = Choisir le dossier du jeu
library-search-again = Chercher à nouveau
library-gameinfo-reset-title = Deadlock a été mis à jour. Les mods sont désactivés
library-gameinfo-reset-text = La mise à jour a retiré de gameinfo.gi les lignes qui chargent les mods. Deadlock démarre sans mods jusqu’à ce que vous appuyiez sur Corriger.
library-gameinfo-fix-now = Corriger
library-pending = Changements en attente
library-applying-what = Application du profil { $name }…
library-applying-why = Vous pouvez continuer à naviguer. Jouer revient quand c’est terminé.
library-applying-step = Étape { $done } sur { $total }
library-applying-linked =
    { $count ->
        [one] { $count } fichier lié
       *[other] { $count } fichiers liés
    }
library-applying-copied =
    { $count ->
        [one] { $count } fichier copié
       *[other] { $count } fichiers copiés
    }
library-applying-both =
    { $linked ->
        [one] { $linked } fichier lié
       *[other] { $linked } fichiers liés
    }, { $copied ->
        [one] { $copied } copié
       *[other] { $copied } copiés
    }
library-applying-left-seconds = Encore environ { $seconds } s
library-applying-left-minutes = Encore environ { $minutes } min { $seconds } s
library-show = Afficher
library-search = Trouver un mod
library-search-clear = Effacer la recherche
library-reorder-hint = Réordonner : faites glisser la poignée, ou donnez-lui le focus et appuyez sur Espace
library-toggle = { $name } activé
library-toggle-missing = Deadlock est introuvable. Choisissez le dossier du jeu pour appliquer les changements
library-grip = Déplacer { $name }, position { $position } sur { $total }
library-more = Autres actions pour { $name }
library-live-picked = { $name } saisi, position { $position } sur { $total }. ↑ ↓ pour déplacer, Espace pour déposer, Échap pour annuler.
library-live-moved = { $name }, position { $position } sur { $total }.
library-live-moved-grabbed = { $name }, position { $position } sur { $total }. Espace pour déposer, Échap pour annuler.
library-live-dropped = { $name } déposé en position { $position } sur { $total }.
library-live-back = { $name } est revenu en position { $position } sur { $total }.
library-live-drag = Relâchez pour déposer { $name } au-dessus de { $above }, en position { $position } sur { $total }.
library-unknown-author = Auteur inconnu
library-gamebanana = GameBanana
library-variants = Variantes
library-active = Active
library-from = de { $archive }
library-toast-enabled = { $name } activé
library-toast-disabled = { $name } désactivé
library-toast-variant = { $name } est passé à { $variant }
library-empty-title = Votre bibliothèque est vide
library-empty-text = Installez des mods depuis le catalogue, ou ajoutez des fichiers .vpk, .zip, .7z ou .rar depuis votre PC. Vous pouvez aussi déposer des fichiers sur cette fenêtre.
library-empty-local-text = En mode local, le catalogue est désactivé. Ajoutez des fichiers .vpk, .zip, .7z ou .rar depuis votre PC, ou déposez-les sur cette fenêtre.
library-browse = Parcourir le catalogue
library-no-match-title = Rien trouvé
library-no-match-text = Essayez un autre mot ou un autre filtre.

## Mod details
library-open-mod-page = Page du mod
library-close-details = Fermer les détails
library-is-on = Activé
library-place = , nº { $place } dans l’ordre
library-is-off = Désactivé
library-files-together = Ils modifient des choses différentes, donc ils fonctionnent ensemble.
library-delete-file = Supprimer ce fichier
library-up-to-date = { $version }, rien de plus récent pour l’instant
library-others = Autres mods
library-no-overlaps = Ne se superpose à aucun
library-show-overlaps = Afficher les superpositions
library-overlaps = Superpositions
library-close-overlaps = Fermer les superpositions
library-no-overlaps-title = Aucune superposition
library-move-top = Placer tout en haut
library-move-up = Monter
library-move-down = Descendre
library-version = Version
library-no-version = Aucune version indiquée
library-imported = Ajouté depuis votre PC
library-newer-in-library = Une version plus récente est dans la bibliothèque.
library-switch-to = Passer à
library-delete-old = Supprimer les anciennes versions
library-older =
    { $count ->
        [one] { $count } ancienne version conservée · { $size }
       *[other] { $count } anciennes versions conservées · { $size }
    }
library-files = Fichiers de ce mod
library-linked = Dans le dossier du jeu · aucun espace disque en plus
library-copied = Copié · { $size } d’espace disque en plus
library-not-in-game = Pas dans le dossier du jeu
library-local-mod = Mod local
library-name = Nom dans votre bibliothèque
library-rename = Renommer
library-link-label = Page GameBanana
library-link-hint = Collez l’adresse du mod pour vérifier ses mises à jour.
library-link = Lier
library-link-done = Lié : { $matched } fichier(s) sur { $total } trouvé(s) sur la page.
library-link-not-a-page = Ce n’est pas une page de mod GameBanana. Collez une adresse comme gamebanana.com/mods/123456.
library-link-removed = Ce mod n’est plus sur GameBanana.
library-link-failed = La page n’a pas pu être lue. Vérifiez l’adresse et réessayez.
library-imported-from = Importé depuis
library-delete-mod = Supprimer le mod
library-open-folder = Ouvrir le dossier

## Overlaps (C1)
library-conflicts-sub = Deux mods activés modifient les mêmes fichiers du jeu. Celui placé plus haut dans la liste l’emporte.
library-wins = L’emporte
library-loses = Perd
library-off = Désactivé
library-in-use = Utilisé
library-conflict-text =
    { $count ->
        [one] Les deux modifient { $count } fichier. Le jeu utilise la version de { $winner }. La copie de { $loser } n’est pas utilisée.
       *[other] Les deux modifient { $count } fichiers. Le jeu utilise les versions de { $winner }. Les copies de ces fichiers de { $loser } ne sont pas utilisées.
    }
library-conflict-off =
    { $count ->
        [one] Les deux modifient { $count } fichier. { $off } est désactivé, donc le jeu utilise la version de { $other }.
       *[other] Les deux modifient { $count } fichiers. { $off } est désactivé, donc le jeu utilise les versions de { $other }.
    }
library-files-count =
    { $count ->
        [one] { $count } fichier
       *[other] { $count } fichiers
    }
library-show-more = Afficher { $count } de plus
library-move-above = Placer { $name } au-dessus
library-disable = Désactiver { $name }
library-pick-variant = Choisir une autre variante
library-no-variants = Aucun des deux mods n’a de variantes
library-done-wins = C’est fait. { $name } l’emporte maintenant
library-done-off = C’est fait. { $off } est désactivé et les fichiers de { $other } sont utilisés
library-identical = Les fichiers identiques ne comptent pas comme une superposition et ne sont pas listés.

## D6 Delete mod
library-d6-title = Supprimer « { $name } » ?
library-d6-files-title = Supprimer des fichiers de « { $name } » ?
library-d6-what =
    { $count ->
        [one] { $count } fichier · { $size }.
       *[other] { $count } fichiers · { $size }.
    }
library-d6-profiles =
    { $count ->
        [one] Utilisé dans { $count } profil : { $names }. Il sera retiré de ce profil et du dossier du jeu.
       *[other] Utilisé dans { $count } profils : { $names }. Il sera retiré de ces profils et du dossier du jeu.
    }
library-d6-no-profiles = Aucun profil ne l’utilise.
library-d6-where = Supprimer
library-d6-permanently = Définitivement
library-d6-recycle-bin = Vers la corbeille
library-d6-permanent-hint = Les fichiers sont supprimés définitivement. C’est irréversible.
library-d6-bin-hint = Vous pourrez le restaurer depuis la corbeille de Windows.
library-d6-confirm = Supprimer le mod
library-d6-confirm-files = Supprimer les fichiers
library-deleted = { $name } supprimé
library-deleted-files =
    { $count ->
        [one] { $count } fichier de { $name } supprimé
       *[other] { $count } fichiers de { $name } supprimés
    }

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-camera = Caméra
library-camera-old-title = Ancienne caméra
library-camera-old-text = Ce skin a été créé avant la mise à jour du jeu du 16 octobre 2026. Avec lui, la caméra se place à l’intérieur du héros et ne le suit plus.
library-camera-old-hint = deadloader peut créer une copie corrigée. Elle occupe { $size } de plus sur le disque ; le fichier d’origine est conservé et vous pouvez y revenir à tout moment.
library-camera-repair = Réparer la caméra
library-camera-repaired-title = Caméra réparée
library-camera-repaired-text = deadloader a créé une copie corrigée de ce skin et l’utilise. Le fichier d’origine est conservé comme version précédente.
library-camera-use-original = Utiliser l’original
library-toast-camera-repaired = Caméra de { $name } réparée.
library-toast-camera-waits = Le fichier réparé sera placé dans le jeu à la fermeture de Deadlock.
library-toast-camera-original = { $name } utilise de nouveau le fichier d’origine.
