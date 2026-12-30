# The Library's pending changes (S9), foreign files (F9, D11), gameinfo.gi (D10) and updates (D5).
library-close = Fermer
library-apply = Appliquer
library-apply-profile = Appliquer { $name }
library-discard-all = Tout abandonner
library-discarded = Modifications annulées
library-bring-back = Rétablir
library-keep = Garder { $name }
library-keep-applied = Garder les changements appliqués
library-undo-this = Annuler ce changement
library-undo-all = Tout annuler
library-close-to-apply = Fermez Deadlock pour appliquer les changements
library-play-applies = Jouer l’applique aussi
library-applied-title = Changements appliqués
library-nothing-pending = Rien en attente
library-all-in-game = Tout le profil { $name } est déjà dans le jeu.
library-running-sub = Deadlock est en cours d’exécution, donc Windows verrouille ses fichiers. Ces changements sont appliqués quand vous fermez le jeu.
library-waiting-sub = Ces changements ne sont pas encore dans le dossier du jeu. Appliquez-les maintenant ou appuyez sur Jouer.
library-switch-sub = Un changement de profil modifie beaucoup de fichiers à la fois, il attend donc votre accord. Appliquez-le ici, ou appuyez sur Jouer pour l’appliquer et lancer le jeu.
library-applied-sub =
    { $count ->
        [one] Deadlock a été fermé à { $time } et le changement fait pendant la partie a été appliqué. Vous pouvez l’annuler jusqu’à votre prochain changement.
       *[other] Deadlock a été fermé à { $time } et les { $count } changements faits pendant la partie ont été appliqués. Vous pouvez les annuler jusqu’à votre prochain changement.
    }
library-undoing-sub =
    { $count ->
        [one] Vous avez annulé le changement appliqué à { $time }, et Deadlock tourne à nouveau. L’annulation est appliquée quand vous fermez le jeu.
       *[other] Vous avez annulé les { $count } changements appliqués à { $time }, et Deadlock tourne à nouveau. L’annulation est appliquée quand vous fermez le jeu.
    }
library-group-enable = Activer · { $count }
library-group-disable = Désactiver · { $count }
library-group-order = Ordre · { $count }
library-group-variant = Variante · { $count }
library-group-version = Version · { $count }
library-group-switch = Changement de profil · { $count }
library-group-undo =
    { $count ->
        [one] Annulation du changement appliqué à { $time }
       *[other] Annulation des { $count } changements appliqués à { $time }
    }
library-change-on = Désactivé → activé
library-change-off = Activé → désactivé
library-change-above = Placé au-dessus de { $name }
library-change-above-wins = Placé au-dessus de { $name } et l’emporte maintenant dans leur conflit
library-change-below = Placé sous { $name }
library-switch-what-happens =
    { $on ->
        [one] 1 mod est activé
       *[other] { $on } mods sont activés
    } · { $off ->
        [one] 1 est désactivé
       *[other] { $off } sont désactivés
    }
library-what-happens = Ce qui se passe dans le dossier du jeu
library-folder-summary =
    { $added ->
        [one] 1 fichier ajouté
       *[other] { $added } fichiers ajoutés
    } · { $removed } retiré(s) · { $renumbered } renuméroté(s)

## Foreign files
library-foreign-title = Autres fichiers du dossier de mods
library-foreign-note = deadloader ne les a pas ajoutés et n’y touche pas, sauf si vous en décidez autrement.
library-collapse = Réduire
library-expand = Développer
library-take = Ajouter à la bibliothèque
library-leave = Laisser tel quel
library-left = Laissé tel quel
library-foreign-open = Ouvrir le dossier contenant { $name }
library-foreign-vpk =
    { $count ->
        [one] VPK, { $count } fichier
       *[other] VPK, { $count } fichiers
    }
library-foreign-vpk-hero =
    { $count ->
        [one] VPK, { $count } fichier, ressemble à un skin pour { $hero }
       *[other] VPK, { $count } fichiers, ressemble à un skin pour { $hero }
    }
library-foreign-unreadable = Un fichier de mod que deadloader ne peut pas lire
library-foreign-replaced = Un fichier qui a remplacé un fichier ajouté par deadloader
library-foreign-dmm = Un fichier de réglages de Deadlock Mod Manager
library-foreign-other = Un fichier qui n’est pas un mod
library-foreign-folder =
    { $count ->
        [one] Dossier, { $count } fichier, aucun mod
       *[other] Dossier, { $count } fichiers, aucun mod
    }
library-foreign-meta = { $size } · ajouté le { $date }
library-taken = { $name } est maintenant dans votre bibliothèque

## D11
library-d11-title = Ajouter { $name } à votre bibliothèque ?
library-d11-lead = deadloader va :
library-d11-step-copy = le copier dans votre bibliothèque comme mod local ({ $size }),
library-d11-step-replace = remplacer le fichier du dossier du jeu par sa propre copie liée,
library-d11-step-enable = l’activer dans le profil { $profile }, en bas de la liste.
library-d11-name = Nom dans votre bibliothèque
library-d11-hint = La bibliothèque garde une copie exacte du fichier d’origine.
library-d11-suggested = { $file } (skin { $hero })

## D10
library-d10-title = Un autre programme a modifié gameinfo.gi
library-d10-what = Un autre programme, souvent Deadlock Mod Manager, a modifié gameinfo.gi. deadloader n’écrase pas les modifications d’un autre programme, donc vos mods ne se chargeront pas tant que le fichier n’est pas rétabli.
library-d10-do = Laissez Steam rétablir le fichier d’origine (Vérifier les fichiers du jeu). deadloader ajoute ensuite ses lignes et vous prévient.
library-d10-diff = Afficher les différences
library-d10-expected = Attendu (original + lignes de deadloader)
library-d10-found = Trouvé maintenant
library-d10-diff-note = En surbrillance : les lignes qu’ajoute deadloader, et les lignes ajoutées par un autre programme.
library-d10-help = Qu’est-ce que ce fichier ?
library-d10-help-text = gameinfo.gi indique à Deadlock quels dossiers charger. Les gestionnaires de mods y ajoutent quelques lignes pour que le jeu charge les mods du dossier de mods. Les mises à jour du jeu réinitialisent le fichier. deadloader corrige cela de lui-même quand le fichier est d’origine.
library-d10-wait-title = Steam vérifie les fichiers de Deadlock
library-d10-wait-text = Quand Steam a terminé, revenez dans deadloader. Il vérifie à nouveau le fichier de lui-même. Vous pouvez aussi vérifier maintenant.
library-d10-fixed = gameinfo.gi est configuré. Les mods se chargent à nouveau
library-d10-fixed-text = Steam a restauré le fichier d’origine et deadloader a ajouté ses lignes. Détails dans Activité → Fichiers.
library-open-file = Ouvrir le fichier
library-not-now = Pas maintenant
library-verify-steam = Vérifier les fichiers du jeu dans Steam
library-check-again = Vérifier à nouveau
library-show-differences = Afficher les différences

## D5
library-update = Mettre à jour
library-update-on-gb = Une version plus récente est sur GameBanana.
library-later = Plus tard
library-d5-title = Mettre à jour { $name } ?
library-d5-installed = Installée
library-d5-new = Nouvelle sur GameBanana
library-d5-downloaded = Téléchargée
library-d5-arrived = Dans la bibliothèque, pas encore active
library-d5-new-meta = Mise à jour le { $date } · { $size } à télécharger
library-d5-download = { $size } à télécharger
library-d5-changed = La nouvelle version a un autre ensemble de fichiers. deadloader les a associés ainsi :
library-d5-same = Ces fichiers sont remplacés par leurs nouvelles versions :
library-d5-map-text = deadloader n’a pas pu déterminer pour chaque fichier lequel le remplace. Choisissez le nouveau fichier pour chacun, ou gardez l’ancien.
library-d5-map-label = Association des fichiers
library-d5-col-old = Fichier installé
library-d5-col-new = Nouveau fichier
library-d5-pick = Nouveau fichier pour { $file }
library-d5-choose = Choisir…
library-d5-keep = Garder l’ancien fichier
library-d5-tag-replaces = Remplace
library-d5-tag-same = Même nom
library-d5-tag-new = Nouveau · sur la page du mod
library-d5-profiles = { $new } devient active dans chaque profil qui utilise { $old }. { $old } reste dans la bibliothèque, vous pouvez y revenir dans les détails du mod.
library-d5-install = Installer la mise à jour
library-d5-confirm-map = Utiliser ces fichiers
library-update-downloading = La mise à jour de { $name } se télécharge. Elle sera installée dès son arrivée.
library-updated = { $name } mis à jour
library-updated-text = Active dans chaque profil qui utilisait l’ancienne version. L’ancienne version est conservée, et vous pouvez y revenir dans les détails du mod.
library-update-already = Cette mise à jour est déjà installée

## N12: the changes applied when Deadlock was closed, each in a few words
library-n12-on = { $name } activé
library-n12-off = { $name } désactivé
library-n12-above = { $name } placé au-dessus de { $other }
library-n12-below = { $name } placé sous { $other }
library-n12-switched = { $name } passé à { $to }
library-n12-files = { $name } : fichiers modifiés

## S9: the file list of a pending apply
library-show-file-list = Afficher la liste des fichiers
library-hide-file-list = Masquer la liste des fichiers
library-file-list = Fichiers dans le dossier du jeu
library-files-added = Ajoutés · { $count }
library-files-removed = Retirés · { $count }
library-files-renumbered = Renumérotés · { $count }
