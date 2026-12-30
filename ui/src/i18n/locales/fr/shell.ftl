# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Navigation principale
nav-catalog = Catalogue
nav-library = Bibliothèque
nav-profiles = Profils
nav-downloads = Téléchargements
nav-activity = Activité
nav-settings = Paramètres
nav-downloads-count = Téléchargements · { $count }
sidebar-collapse = Réduire la barre latérale
sidebar-collapse-hint = Réduire la barre latérale. F6 passe de la barre latérale à la page et inversement
sidebar-expand = Développer la barre latérale
sidebar-close = Fermer la barre latérale
profile-applied = Dans le jeu
profile-not-applied = Pas encore dans le jeu
profile-button = Profil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Voir les changements
profile-see-changes =
    { $count ->
        [one] Voir { $count } changement
       *[other] Voir { $count } changements
    }
game-found = Deadlock trouvé
game-running = Deadlock est lancé
game-missing = Deadlock introuvable
game-on-drive = Deadlock sur { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Cliquez pour ouvrir Paramètres → Jeu
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = en ligne
status-offline = hors ligne
status-local = mode local
network-offline = Hors ligne
network-title-online = En ligne. Cliquez pour ouvrir Activité
network-title-running =
    En ligne. { $count ->
        [one] { $count } requête en cours
       *[other] { $count } requêtes en cours
    }. Cliquez pour ouvrir Activité
network-title-offline = Hors ligne. Affichage du catalogue enregistré à { $time }. Cliquez pour ouvrir Activité
network-title-local = Mode local. Aucune requête réseau. Cliquez pour ouvrir Activité
play = Jouer
play-applying = Application…
play-running = Deadlock est déjà lancé
play-missing = Deadlock est introuvable. Choisissez d’abord le dossier du jeu
window-minimize = Réduire
window-maximize = Agrandir
window-close = Fermer
play-confirm-title = Appliquer { $profile } et lancer Deadlock ?
play-confirm-off =
    { $count ->
        [one] 1 mod sera désactivé :
       *[other] { $count } mods seront désactivés :
    }
play-confirm-on =
    { $count ->
        [one] 1 mod sera activé : { $mods }.
       *[other] { $count } mods seront activés : { $mods }.
    }
play-confirm-keep = { $applied } reste dans vos profils. Vous pouvez y revenir à tout moment.
play-confirm-cancel = Annuler
play-confirm-play = Appliquer et jouer
toast-dismiss = Ignorer

# What the start found (toasts).
notice-swept = Fichiers restants de la bibliothèque supprimés, qu’aucun mod n’utilisait : { $count }
notice-broken-profiles = Profils impossibles à lire : { $names }
notice-broken-profiles-text = Leurs fichiers sont laissés tels quels.
notice-settings-corrected = Certains paramètres ont été remis à leur valeur par défaut
notice-settings-corrected-text = Ils étaient inutilisables tels qu’ils étaient écrits : { $fields }.
notice-open-profiles = Ouvrir les profils
notice-open-settings = Ouvrir les paramètres
