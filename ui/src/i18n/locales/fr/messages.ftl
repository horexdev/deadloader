## Notifications

n1 = Deadlock a été mis à jour. Les mods sont réactivés
    .why = Chaque mise à jour du jeu désactive les mods. deadloader les a réactivés.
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
           *[other] { "" }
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
            [steam] Steam n’est peut-être pas installé sur ce PC.
           *[other] Steam ou Deadlock n’est pas installé, ou le dossier du jeu a été déplacé.
        }
    .todo =
        { $reason ->
            [steam] Ouvrez Steam vous-même et continuez là-bas.
           *[other] Choisissez vous-même le dossier du jeu.
        }
e3 = Un autre programme a modifié gameinfo.gi, un fichier du jeu.
    .why = Vos mods ne se chargeront pas tant que ce fichier n’est pas rétabli. Deadlock Mod Manager le modifie souvent.
    .todo = Vérifiez les fichiers du jeu dans Steam. deadloader s’occupe du reste.
e4 = Impossible d’afficher le catalogue.
    .why = Votre bibliothèque et vos profils fonctionnent toujours.
    .todo = Vérifiez s’il existe une mise à jour de deadloader, ou réessayez plus tard.
e5 = GameBanana a des problèmes en ce moment.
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
        [local_mode] Le mode local est activé, donc deadloader ne va pas sur Internet.
        [download] Le mod n’a pas été téléchargé.
       *[other] deadloader n’a pas pu se connecter.
    }
    .todo =
        { $reason ->
            [local_mode] Activez le catalogue dans Paramètres pour télécharger des mods.
           *[other] Vérifiez votre connexion Internet et réessayez.
        }
e7 = Le fichier téléchargé est endommagé.
    .todo = Téléchargez-le à nouveau.
e8 =
    { $reason ->
        [not_a_vpk] Le fichier du mod est endommagé.
       *[damaged] Impossible d’extraire l’archive.
    }
    .why =
        { $reason ->
            [not_an_archive] Le fichier n’est pas une archive ZIP, 7z ou RAR.
            [encrypted] Elle est protégée par un mot de passe.
            [unsupported] deadloader ne sait pas ouvrir ce type d’archive.
            [not_a_vpk] deadloader ne peut pas lire { $entry }.
           *[damaged] Elle semble endommagée.
        }
    .todo =
        { $reason ->
            [encrypted] Extrayez-la vous-même, puis ajoutez le fichier .vpk avec « Ajouter depuis votre PC ».
            [unsupported] Extrayez-la vous-même, puis ajoutez le fichier .vpk avec « Ajouter depuis votre PC ».
           *[damaged] Essayez un autre fichier de ce mod, ou prévenez son auteur.
        }
e9 =
    { $reason ->
        [ratio] Cette archive est peut-être dangereuse.
       *[other] L’archive est trop volumineuse.
    }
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
            [ratio] { $entry } est empaqueté comme le sont souvent les archives malveillantes.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader ne peut pas extraire cette archive RAR.
    .todo = Installez 7-Zip (gratuit) et réessayez. Le fichier téléchargé est conservé.
e12 = Espace disque insuffisant.
    .why =
        { $reason ->
            [space] Il faut { $needed }, mais seuls { $available } sont libres.
           *[full] Le disque est plein.
        }
    .todo = Libérez de l’espace ou supprimez d’anciennes versions de mods dans la Bibliothèque, puis réessayez.
e13 = Impossible d’appliquer les modifications tant que Deadlock est en cours d’exécution.
    .todo = Fermez Deadlock. deadloader applique les modifications juste après.
e14 = Un fichier de mod est manquant ou endommagé dans la bibliothèque.
    .todo = Supprimez le mod et installez-le de nouveau.
e15 = Impossible d’ouvrir le lien.
    .why = Aucun navigateur par défaut n’est défini dans Windows.
    .todo = Copiez le lien et ouvrez-le vous-même.
e16 =
    { $reason ->
        [bad_address] GameBanana a donné une adresse qui ne fonctionne pas.
       *[not_listed]
            { $site ->
                [named] deadloader ne s’est pas connecté à un site inconnu, { $host }.
               *[unnamed] deadloader ne s’est pas connecté à un site inconnu.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Réessayez plus tard.
           *[not_listed] Si vous lui faites confiance, autorisez-le dans Paramètres → Avancé.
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
           *[other] { "" }
        }
    .todo = Fermez les autres programmes et réessayez.
e19 = Impossible de charger l’image.
    .todo = Réessayez plus tard.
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
    .todo = Choisissez un autre nom, sans point à la fin et sans \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader ne peut pas lire vos paramètres.
        [manifest] deadloader ne peut pas lire votre bibliothèque.
       *[other] deadloader ne peut pas lire son fichier { $file }.
    }
    .why =
        { $reason ->
            [newer] Le fichier a été enregistré par une version plus récente de deadloader.
           *[damaged] Le fichier { $file } est endommagé.
        }
    .todo =
        { $reason ->
            [newer] Mettez à jour deadloader.
           *[damaged]
                { $kind ->
                    [settings] Les paramètres par défaut sont utilisés pour l’instant. Le fichier est laissé tel quel.
                    [manifest] Si le dossier deadloader-data contient un fichier manifest.json.bak, fermez deadloader, supprimez manifest.json et renommez le fichier .bak en manifest.json.
                   *[other] Si vous avez une sauvegarde, restaurez le fichier à partir de celle-ci.
                }
        }
e24 = Le fichier n’est plus sur GameBanana.
    .why = L’auteur l’a supprimé ou remplacé.
    .todo = Ouvrez la page du mod pour choisir un autre fichier, ou recherchez des mises à jour du mod.
e25 = Un problème est survenu du côté de GameBanana.
    .todo = Réessayez plus tard. Si cela se reproduit, signalez-le sur la page GitHub de deadloader.
e26 = La caméra de ce skin n’a pas pu être réparée.
    .todo = Mettez le mod à jour s’il existe une version plus récente, ou laissez-le désactivé. Le fichier d’origine n’a pas changé.
e27 = Le mod n’a pas été téléchargé.
    .why = Ce fichier n’est pas disponible sur GameBanana pour le moment.
    .todo = Réessayez plus tard ou choisissez un autre fichier sur la page du mod.
internal = Un problème est survenu dans deadloader.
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
