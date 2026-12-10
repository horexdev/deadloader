# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Progression de la configuration
wizard-caption-setup = Première configuration
wizard-caption-changed = Avis mis à jour
wizard-caption-catalog = Activer le catalogue
wizard-caption-review = Avis du premier lancement
wizard-language = Langue
wizard-step-welcome = Bienvenue
wizard-step-risks = Risques
wizard-step-network = Réseau
wizard-step-privacy = Confidentialité
wizard-step-updates = Mises à jour
wizard-step-setup = Configuration
wizard-step-of = Étape { $n } sur 6
wizard-changed-of =
    { $count ->
        [one] { $count } étape modifiée
       *[other] { $count } étapes modifiées
    }
wizard-meta-changed = Modifiée
wizard-meta-kept = Inchangée
wizard-back = Retour
wizard-next = Suivant
wizard-finish = Terminer la configuration
wizard-continue = Continuer
wizard-close = Fermer
wizard-cancel = Annuler
wizard-to-catalog = Le catalogue s’ouvre ensuite.
wizard-to-library = Votre bibliothèque s’ouvre ensuite (mode local).

# Step 1
wizard-s1-title = Bienvenue dans deadloader
wizard-s1-lead = deadloader installe des mods Deadlock depuis GameBanana ou depuis votre PC, et vous montre chaque modification qu’il effectue.
wizard-f1a = Il ajoute des fichiers de mods au dossier de mods et trois lignes à
wizard-f1b = (le fichier du jeu qui indique à Deadlock de charger les mods).
wizard-f2 = Dans Paramètres, Restaurer retire du jeu les fichiers et les lignes de deadloader.
wizard-f3a = Toutes ses données restent dans le dossier
wizard-f3b = à côté de
wizard-f3c = .
wizard-f4 = deadloader n’est affilié ni à Valve ni à GameBanana.
wizard-f5 = Logiciel libre sous licence GPL-3, fourni sans aucune garantie.
wizard-licence = Licence (GPL-3)
wizard-source = Code source

# Step 2
wizard-s2-title = Les mods sont à vos risques
wizard-r1 = Valve n’a aucune règle officielle sur les mods pour Deadlock. Utiliser des mods est votre décision et votre risque.
wizard-r2 = Les mises à jour du jeu peuvent casser des mods. deadloader se reconfigure après une mise à jour, mais un mod peut ne plus marcher tant que son auteur ne l’a pas mis à jour.
wizard-r3 = Les mods sont créés par d’autres personnes, sous leurs propres licences. deadloader ne peut pas garantir leur contenu. Pour chaque fichier, il affiche le résultat de l’antivirus de GameBanana.
wizard-agree = Je comprends que deadloader modifie des fichiers du jeu et que j’utilise les mods à mes risques.
wizard-agree-note = Cela confirme les étapes 1 et 2. C’est nécessaire pour continuer.
wizard-agree-error = Cochez cette case pour continuer.
wizard-agree-reason = Cochez d’abord la case.

# Step 3
wizard-s3-title = Réseau et GameBanana
wizard-s3-lead = Le catalogue utilise l’API non officielle de GameBanana. Il contacte ces hôtes :
wizard-hosts = Hôtes
wizard-host-api = catalogue et pages des mods
wizard-host-images = miniatures et galerie
wizard-host-files = téléchargements
wizard-host-cache = téléchargements (files.gamebanana.com y redirige)
wizard-host-new = Nouveau
wizard-s3-images = Les images d’autres hôtes dans les descriptions de mods ne se chargent qu’après votre autorisation, hôte par hôte. Chaque requête figure dans
wizard-s3-images-end = .
wizard-activity = l’Activité
wizard-s3-tos = Utiliser le catalogue, c’est utiliser GameBanana : leurs conditions d’utilisation s’appliquent, et GameBanana exige que ses utilisateurs aient au moins 13 ans.
wizard-tos = Conditions d’utilisation de GameBanana
wizard-choice = Comment voulez-vous commencer ?
wizard-use-catalog = Utiliser le catalogue
wizard-use-catalog-text = Parcourez et installez des mods depuis GameBanana. deadloader se connecte aux hôtes ci-dessus.
wizard-local = Pas maintenant (mode local)
wizard-local-text = deadloader ne se connecte pas à Internet et vous ajoutez les mods depuis votre PC. Vous pourrez activer le catalogue plus tard dans Paramètres.
wizard-choice-error = Choisissez l’une des deux options.
wizard-choice-reason = Choisissez d’abord une option.
wizard-last-time = Votre choix précédent
wizard-changed-title = Ce qui a changé ({ $date })
wizard-changed-foot = Vous avez confirmé les autres étapes le { $date }. Elles n’ont pas changé.

# Step 4
wizard-s4-title = Votre vie privée
wizard-p1 = Ni compte ni télémétrie. deadloader envoie les requêtes de l’étape précédente, plus la vérification des mises à jour si vous l’activez à l’étape suivante.
wizard-p1-local = Ni compte ni télémétrie. Vous avez choisi le mode local, donc deadloader ne se connecte pas à Internet.
wizard-p2a = Les journaux restent sur ce PC, dans le dossier
wizard-p2b = — et masquent votre nom d’utilisateur Windows :
wizard-p3 = La fenêtre utilise Microsoft WebView2, fourni avec Windows et mis à jour par Windows. deadloader désactive ses fonctions en ligne.
wizard-p4 = Vous pouvez toujours voir ce que deadloader a fait dans
wizard-p4-end = .

# Step 5
wizard-s5-title = Mises à jour de deadloader
wizard-u1 = deadloader peut vérifier sur GitHub, au démarrage, s’il existe une version plus récente.
wizard-updates-label = Rechercher les nouvelles versions de deadloader sur GitHub au démarrage
wizard-updates-on = Activé
wizard-updates-off = Désactivé (par défaut)
wizard-updates-na = Indisponible en mode local
wizard-u2a = Si activé, deadloader envoie une requête à
wizard-u2b = à chaque démarrage et vous dit si une nouvelle version existe.
wizard-u3 = Vous faites la mise à jour vous-même : téléchargez la nouvelle version sur GitHub. deadloader ne remplace pas ses propres fichiers.
wizard-u4 = Indisponible en mode local, où deadloader ne se connecte pas à Internet. Activez le catalogue dans Paramètres pour utiliser cette option.
wizard-u5 = Vous pourrez modifier cela plus tard dans Paramètres → Général.

# Step 6
wizard-s6-title = Configuration
wizard-s6-lead = deadloader a cherché Deadlock et vérifié quelques points. Rien n’est encore modifié. Vous pourrez tout changer plus tard dans Paramètres.
wizard-checking = Vérification…
wizard-topic-game = Jeu
wizard-topic-exe = Emplacement de deadloader
wizard-topic-disk = Espace disque
wizard-topic-foreign = Dossier de mods
wizard-topic-gameinfo = Fichier du jeu pour les mods
wizard-game-found = Deadlock trouvé
wizard-game-chosen = Dossier choisi
wizard-change = Modifier…
wizard-game-missing = Deadlock introuvable
wizard-game-missing-text = Steam ou Deadlock n’est pas installé, ou le dossier du jeu a été déplacé. Choisissez le dossier du jeu maintenant ou plus tard dans Paramètres → Jeu.
wizard-browse = Parcourir…
wizard-browse-title = Choisir le dossier du jeu
wizard-help = Aide
wizard-help-a = Dans Steam : clic droit sur Deadlock → Gérer → Parcourir les fichiers locaux. Choisissez ce dossier. Il se termine généralement par
wizard-help-b = .
wizard-exe-ok = Dans un dossier permanent
wizard-exe-downloads = deadloader est dans votre dossier Téléchargements
wizard-exe-desktop = deadloader est sur votre Bureau
wizard-exe-warn-a = Ses données sont à côté de l’exe, donc un nettoyage supprimerait votre bibliothèque et vos profils. Fermez deadloader, déplacez tout le dossier vers un emplacement permanent, par exemple
wizard-exe-warn-b = , et relancez-le depuis là.
wizard-open-folder = Ouvrir le dossier
wizard-opened = Ouvert dans l’Explorateur
wizard-linked = Les mods sont liés et n’occupent pas d’espace disque en plus
wizard-linked-text = deadloader et Deadlock sont sur le même lecteur ({ $drive }).
wizard-copied = Les mods seront copiés
wizard-copied-text = deadloader est sur { $data } et Deadlock sur { $game }. Chaque mod activé occupe sa taille une deuxième fois. La Bibliothèque marque ces mods « Copié ».
wizard-learn-more = En savoir plus
wizard-drives-more = Un lien permet au jeu d’utiliser le fichier de la bibliothèque sans seconde copie. Windows ne lie que des fichiers situés sur le même lecteur. Si deadloader est aussi sur { $game }, rien n’est copié.
wizard-foreign-none = Aucun autre fichier dans le dossier de mods
wizard-foreign-none-text = Le dossier de mods ne contient aucun fichier d’autres programmes.
wizard-foreign-some =
    { $count ->
        [one] { $count } autre fichier dans le dossier de mods
       *[other] { $count } autres fichiers dans le dossier de mods
    }
wizard-foreign-some-text = Un autre gestionnaire de mods ou une installation manuelle les a probablement ajoutés. deadloader les laisse tels quels. Vous pourrez les examiner plus tard dans la Bibliothèque.
wizard-show-files = Afficher les fichiers
wizard-hide-files = Masquer les fichiers
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Sera configuré
wizard-gi-setup-a = deadloader ajoute trois lignes à
wizard-gi-setup-b = quand vous appliquez des mods pour la première fois. Rien n’est modifié maintenant.
wizard-gi-ours = Déjà configuré
wizard-gi-ours-text = Les lignes de deadloader sont déjà là.
wizard-gi-foreign = Modifié par un autre programme
wizard-gi-foreign-text = Le fichier ne correspond pas à l’original. C’est souvent le fait de Deadlock Mod Manager. deadloader n’écrase pas les modifications d’un autre programme et vous expliquera quoi faire après la configuration.
wizard-what-is = Qu’est-ce que c’est ?
wizard-gi-more = est un fichier du jeu qui indique à Deadlock quels dossiers charger. Vérifier les fichiers du jeu dans Steam règle généralement le problème. deadloader ajoute ensuite ses lignes.

# E1
wizard-nw-title = deadloader ne peut pas enregistrer ses données.
wizard-nw-why-a = Windows n’autorise pas l’enregistrement de fichiers dans le dossier de
wizard-nw-why-b = (par exemple dans Program Files).
wizard-nw-path = Dossier de deadloader
wizard-nw-do = Que faire
wizard-nw-s1 = Quittez deadloader.
wizard-nw-s2a = Déplacez tout le dossier vers un emplacement où vous pouvez enregistrer des fichiers, par exemple
wizard-nw-s2b = . N’utilisez pas Program Files.
wizard-nw-s3a = Lancez
wizard-nw-s3b = depuis le nouvel emplacement.
wizard-nw-why-folder = deadloader garde tout à côté de l’exe. Rien n’est dispersé sur votre PC, et supprimer le dossier suffit à retirer entièrement deadloader.
wizard-nw-details = Détails
wizard-nw-copy = Copier les détails
wizard-nw-copied = Copié
wizard-nw-no-log = Non enregistré dans le journal, car deadloader ne peut pas y enregistrer de fichiers.
wizard-exit = Quitter
