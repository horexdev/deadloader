## Notifications

n1 = Deadlock a été mis à jour. Les mods sont réactivés
    .why = La mise à jour a retiré de gameinfo.gi les lignes qui chargent les mods. deadloader les a remises.
n2 = { $name } installé et activé
n3 =
    { $count ->
        [one] { $count } mise à jour de mod disponible
       *[other] { $count } mises à jour de mods disponibles
    }
n4 = Deadlock est en cours d’exécution
    .why = Vos modifications sont appliquées quand vous fermez le jeu.
    .pending =
        { $count ->
            [one] { $count } modification en attente
           *[other] { $count } modifications en attente
        }
n5 =
    { $reason ->
        [completed] Une modification interrompue a été terminée
       *[undone] Une modification interrompue a été annulée. Le dossier du jeu est tel qu’il était
    }
n6 =
    { $count ->
        [one] { $count } fichier du dossier de mods n’a pas été ajouté par deadloader
       *[other] { $count } fichiers du dossier de mods n’ont pas été ajoutés par deadloader
    }
n7 =
    { $when ->
        [today] Hors ligne. Affichage du catalogue enregistré à { $saved }
       *[earlier] Hors ligne. Affichage du catalogue enregistré le { $saved }
    }
    .why = Les téléchargements reprennent dès que vous êtes de nouveau en ligne.
n8 =
    { $count ->
        [one] Profil « { $name } » appliqué. { $count } mod activé
       *[other] Profil « { $name } » appliqué. { $count } mods activés
    }
n9 = deadloader { $version } est disponible
n10 = Le mode local est activé
    .why = Le catalogue est désactivé et deadloader ne se connecte pas à Internet.
n11 = deadloader et Deadlock sont sur des lecteurs différents, donc les mods sont copiés
    .why = Cela occupe { $size } d’espace disque en plus.
n12 =
    { $count ->
        [one] Deadlock a été fermé. { $count } modification appliquée
       *[other] Deadlock a été fermé. { $count } modifications appliquées
    }

## Errors: what happened, why, what to do

e1 = deadloader ne peut pas enregistrer ses données.
    .why =
        { $reason ->
            [access_denied] Windows n’autorise pas l’enregistrement de fichiers dans le dossier de deadloader.exe, par exemple dans « Programmes » (Program Files).
            [in_use] Un autre programme, souvent un antivirus, a ouvert l’un des fichiers de deadloader.
           *[other] Windows n’a pas pu enregistrer de fichiers dans le dossier de deadloader.exe.
        }
    .todo =
        { $reason ->
            [in_use] Fermez les autres programmes et réessayez.
           *[other] Déplacez le dossier de deadloader vers un emplacement où vous pouvez enregistrer des fichiers, par exemple D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam ne s’est pas ouvert.
       *[other] Deadlock est introuvable.
    }
    .why =
        { $reason ->
            [steam] Steam n’est pas installé, ou Windows ne sait pas ouvrir les liens Steam.
           *[other] Steam ou Deadlock n’est pas installé, ou le dossier du jeu a été déplacé.
        }
    .todo =
        { $reason ->
            [steam] Ouvrez Steam vous-même et continuez là-bas.
           *[other] Choisissez vous-même le dossier du jeu.
        }
e3 = Un autre programme a modifié gameinfo.gi.
    .why = Le fichier ne correspond pas à l’original. C’est souvent le fait de Deadlock Mod Manager. deadloader n’écrase pas les modifications d’un autre programme.
    .todo = Vérifiez les fichiers du jeu dans Steam. deadloader ajoute ensuite ses lignes.
e4 = Le catalogue est indisponible.
    .why = GameBanana a changé le fonctionnement de son catalogue, et cette version de deadloader ne peut pas le lire. Votre bibliothèque et vos profils fonctionnent toujours.
    .todo = Vérifiez s’il existe une mise à jour de deadloader, ou réessayez plus tard.
e5 = GameBanana est surchargé.
    .why =
        { $reason ->
            [rate_limited] Trop de requêtes en peu de temps.
            [server] Le serveur de GameBanana a signalé une erreur.
            [not_working] GameBanana ne fonctionne pas bien en ce moment.
           *[other] Trop de requêtes, ou une erreur du serveur.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader réessaie dans { $retry_in_s } seconde.
                   *[other] deadloader réessaie dans { $retry_in_s } secondes.
                }
           *[later] deadloader réessaie dans un instant.
        }
e6 =
    { $reason ->
        [gave_up] Le mod n’a pas été téléchargé.
       *[other] Échec du téléchargement.
    }
    .why =
        { $reason ->
            [local_mode] Le mode local est activé et deadloader ne se connecte pas à Internet.
            [dns] L’adresse du serveur de téléchargement est introuvable.
            [connect] deadloader n’a pas pu se connecter au serveur de téléchargement.
            [tls] Impossible d’établir une connexion sécurisée avec le serveur de téléchargement.
            [timeout] Le serveur a mis trop de temps à répondre.
            [connection_lost] La connexion a été perdue.
            [http_status] Le serveur a répondu par une erreur (HTTP { $status }).
            [gave_up] { "" }
           *[other] Le téléchargement a été interrompu.
        }
    .todo =
        { $reason ->
            [local_mode] Activez le catalogue dans Paramètres pour télécharger des mods.
            [gave_up] Vérifiez votre connexion Internet et réessayez.
           *[other] Il reprend là où il s’est arrêté.
        }
e7 = Le fichier téléchargé est endommagé.
    .why =
        { $reason ->
            [size] Sa taille ne correspond pas à celle indiquée par GameBanana.
           *[checksum] Sa somme de contrôle ne correspond pas à celle indiquée par GameBanana.
        }
    .todo = Téléchargez-le à nouveau.
e8 = Impossible d’extraire l’archive.
    .why =
        { $reason ->
            [not_an_archive] Le fichier n’est pas une archive ZIP, 7z ou RAR. Le téléchargement est peut-être incomplet.
            [damaged] L’archive est endommagée.
            [encrypted] L’archive est protégée par un mot de passe.
            [unsupported] Elle utilise une méthode de compression que deadloader ne sait pas lire.
            [not_a_vpk] { $entry } n’est pas un fichier .vpk valide.
           *[other] Elle est endommagée ou utilise un format non pris en charge.
        }
    .todo = Essayez un autre fichier de ce mod, ou signalez le problème à son auteur.
e9 = L’archive est trop volumineuse pour être extraite en toute sécurité.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Une fois extraite, elle ferait { $unpacked }. La limite est de { $limit }.
                   *[no] Une fois extraite, elle dépasse { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Elle contient { $found } fichier de mod. La limite est de { $limit }.
                   *[other] Elle contient { $found } fichiers de mod. La limite est de { $limit }.
                }
            [ratio] { $entry } est compressé plus de { $limit } fois, ce qui est typique d’une archive malveillante.
            [memory] Son extraction nécessite { $needed } de mémoire. La limite est de { $limit }.
           *[other] Elle dépasse l’une des limites de sécurité des archives.
        }
    .todo =
        { $reason ->
            [memory] Essayez un autre fichier de ce mod.
            [ratio] N’installez cette archive que si vous faites confiance à sa provenance. Augmentez ensuite la limite dans Paramètres → Avancé.
           *[other] Si vous lui faites confiance, augmentez la limite dans Paramètres → Téléchargements.
        }
e10 = Aucun fichier de mod dans cette archive.
    .why =
        { $listing ->
            [files] Elle ne contient aucun fichier .vpk, seulement { $contents }.
           *[empty] L’archive est vide.
        }
    .todo = Essayez un autre fichier de ce mod. deadloader n’installe que des fichiers de mod .vpk.
e11 = Impossible d’extraire les archives RAR sur ce PC.
    .why = L’outil intégré à Windows ne peut pas lire ce RAR, et ni 7-Zip ni WinRAR n’ont été trouvés.
    .todo = Installez 7-Zip (gratuit) et réessayez. Le fichier téléchargé est conservé.
e12 = Espace disque insuffisant.
    .why =
        { $reason ->
            [space] Il faut { $needed }, mais seuls { $available } sont libres.
           *[full] Le disque est plein.
        }
    .todo = Libérez de l’espace ou supprimez d’anciennes versions de mods dans la Bibliothèque, puis réessayez.
e13 = Impossible d’appliquer les modifications tant que Deadlock est en cours d’exécution.
    .why = Windows verrouille les fichiers du jeu tant qu’il tourne.
    .todo = Fermez Deadlock. deadloader applique les modifications juste après.
e14 = Un fichier de mod est manquant ou endommagé dans la bibliothèque.
    .why = Il a été modifié ou supprimé en dehors de deadloader.
    .todo = Supprimez le mod et installez-le de nouveau.
e15 = Impossible d’ouvrir le lien.
    .why = Aucun navigateur par défaut n’est défini dans Windows.
    .todo = Copiez le lien et ouvrez-le vous-même.
e16 = Requête bloquée.
    .why =
        { $reason ->
            [not_https] Le serveur a redirigé vers une adresse sans HTTPS. deadloader ne suit pas ce type de redirection.
            [bad_redirect] Le serveur a envoyé une redirection que deadloader ne peut pas suivre.
            [too_many_redirects] Le serveur a effectué trop de redirections.
           *[not_listed] { $host } ne figure pas dans la liste des hôtes autorisés ; deadloader ne s’y est donc pas connecté.
        }
    .todo =
        { $reason ->
            [not_listed] Si vous faites confiance à cet hôte, autorisez-le dans Paramètres → Avancé. Sinon, vous pouvez ignorer ce message.
           *[not_https] Réessayez plus tard.
        }
e17 = Impossible d’importer le profil.
    .why =
        { $reason ->
            [newer] Il a été créé par une version plus récente de deadloader.
            [unreadable] Le fichier est illisible. Il a peut-être été déplacé, supprimé ou ouvert par un autre programme.
           *[not_a_profile] Ce fichier n’est pas un profil deadloader.
        }
    .todo =
        { $reason ->
            [newer] Mettez à jour deadloader, puis importez à nouveau le profil.
            [unreadable] Vérifiez que le fichier est toujours là et qu’aucun autre programme ne l’a ouvert, puis réessayez.
           *[not_a_profile] Vérifiez que vous avez choisi le bon fichier.
        }
e18 = Impossible de modifier les fichiers du dossier du jeu.
    .why =
        { $reason ->
            [access_denied] Windows a refusé l’accès au dossier du jeu.
            [in_use] Un fichier est utilisé par un autre programme, comme un antivirus ou un autre gestionnaire de mods.
           *[other] Windows n’a pas pu modifier les fichiers.
        }
    .todo = Fermez les autres programmes et réessayez.
e19 = Impossible de charger l’image.
    .why =
        { $reason ->
            [no_response] L’hôte n’a pas répondu.
            [not_an_image] Le fichier n’est pas une image.
            [too_large] L’image est trop volumineuse.
           *[other] L’hôte n’a pas envoyé d’image utilisable.
        }
    .todo = L’espace réservé reste affiché. Vous pouvez réessayer.
e20 = Trop de mods sont activés.
    .why =
        { $free ->
            [one] Le jeu peut encore charger { $free } fichier de mod. Ce profil en demande { $wanted }.
           *[other] Le jeu peut encore charger { $free } fichiers de mod. Ce profil en demande { $wanted }.
        }
    .todo = Désactivez quelques mods ou choisissez moins d’add-ons.
e21 = Un profil nommé « { $name } » existe déjà.
    .why = Les majuscules ne comptent pas, donc « Main » et « main » sont le même nom.
    .todo = Choisissez un autre nom.
e22 = « { $name } » ne peut pas servir de nom de profil.
    .why = Windows ne l’accepte pas comme nom de fichier. Exemples : CON, un point à la fin, ou l’un des caractères \ / : * ? " < > |.
    .todo = Choisissez un autre nom.
e23 = deadloader ne peut pas lire son fichier { $file }.
    .why =
        { $reason ->
            [damaged_at] Le fichier est endommagé (ligne { $line }, colonne { $column }).
            [damaged] Le fichier est endommagé.
            [newer] Il a été créé par une version plus récente de deadloader.
           *[invalid] Son contenu ne correspond pas à ce qu’attend deadloader.
        }
    .todo =
        { $kind ->
            [settings] Les paramètres par défaut sont utilisés pour l’instant. Le fichier est laissé tel quel.
            [manifest] Restaurez manifest.json.bak, ou mettez à jour deadloader.
           *[other] Restaurez le fichier à partir d’une sauvegarde, ou mettez à jour deadloader.
        }
e24 = Le fichier n’est plus sur GameBanana.
    .why = L’auteur l’a supprimé ou remplacé.
    .todo = Ouvrez la page du mod pour choisir un autre fichier, ou recherchez des mises à jour du mod.
e25 = GameBanana a refusé la requête.
    .why = Le serveur a répondu avec le code { $status }. C’est généralement temporaire.
    .todo = Réessayez plus tard. Si cela se reproduit, signalez-le sur la page GitHub de deadloader.
e26 = La caméra de ce skin n’a pas pu être réparée.
    .why =
        { $reason ->
            [unsupported] Son modèle de héros est enregistré d’une façon que deadloader ne sait pas réécrire ; rien n’a été modifié.
            [nothing] deadloader n’a trouvé dans le fichier aucun modèle de héros avec l’ancienne caméra.
            [unreadable] Le fichier de la bibliothèque n’a pas pu être lu.
           *[not_repaired] La copie corrigée avait toujours l’ancienne caméra ; deadloader l’a supprimée.
        }
    .todo = Mettez le mod à jour si son auteur propose une version plus récente, ou laissez-le désactivé. Le fichier d’origine n’a pas été modifié.
e27 = Le mod n’a pas été téléchargé.
    .why = Ce fichier n’est pas disponible sur GameBanana pour le moment.
    .todo = Réessayez plus tard ou choisissez un autre fichier sur la page du mod.
internal = Une erreur s’est produite dans deadloader.
    .why = C’est un bug de deadloader. Vous n’avez rien fait de mal.
    .todo = Réessayez. Si cela continue, signalez-le en joignant l’entrée du journal indiquée dans Détails.

## Buttons named in the texts above

action-retry = Réessayer
action-open-release-page = Ouvrir la page de la version

## Shared pieces

log-entry = Entrée du journal { $id }
list-more =
    { $count ->
        [one] { $count } autre
       *[other] { $count } autres
    }

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } octet
       *[other] { $count } octets
    }
size-kb = { $value } Ko
size-mb = { $value } Mo
size-gb = { $value } Go
size-tb = { $value } To
