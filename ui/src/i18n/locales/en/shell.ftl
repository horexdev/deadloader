# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Main
nav-catalog = Catalog
nav-library = Library
nav-profiles = Profiles
nav-downloads = Downloads
nav-activity = Activity
nav-settings = Settings
nav-pending = Pending changes
nav-pending-count = Pending changes: { $count }
nav-downloads-count = Downloads · { $count }
sidebar-collapse = Collapse sidebar
sidebar-collapse-hint = Collapse sidebar. F6 switches between the sidebar and the page
sidebar-expand = Expand sidebar
sidebar-close = Close sidebar
profile-applied = Applied to the game
profile-not-applied = Selected · not applied
profile-button = Profile { $name } · { $state }
game-found = Deadlock found
game-running = Deadlock is running
game-missing = Deadlock not found
game-on-drive = { $status } · { $drive }
game-at-path = { $status } · { $path }
network-online = Online
network-offline = Offline
network-offline-detail = saved catalog from { $time }
network-local = Local mode
network-local-detail = no requests
network-title-online = Online. Click to open Activity
network-title-running =
    Online. { $count ->
        [one] { $count } request running
       *[other] { $count } requests running
    }. Click to open Activity
network-title-offline = Offline. Showing the catalog saved at { $time }. Click to open Activity
network-title-local = Local mode. No network requests. Click to open Activity
play = Play
play-applying = Applying…
play-running = Deadlock is already running
play-missing = Deadlock wasn’t found. Choose the game folder first
window-minimize = Minimise
window-maximize = Maximise
window-close = Close
play-confirm-title = Apply { $profile } and start Deadlock?
play-confirm-off =
    { $count ->
        [one] 1 mod will be disabled:
       *[other] { $count } mods will be disabled:
    }
play-confirm-on =
    { $count ->
        [one] 1 mod will be enabled: { $mods }.
       *[other] { $count } mods will be enabled: { $mods }.
    }
play-confirm-keep = { $applied } stays in your profiles. You can switch back any time.
play-confirm-cancel = Cancel
play-confirm-play = Apply and play
toast-dismiss = Dismiss

# What the start found (toasts).
notice-swept = Deleted leftover library files that no mod used: { $count }
notice-broken-profiles = Profiles that couldn’t be read: { $names }
notice-broken-profiles-text = Their files are left as they are.
notice-settings-corrected = Some settings were set back to their defaults
notice-settings-corrected-text = They couldn’t be used as written: { $fields }.
notice-open-profiles = Open Profiles
notice-open-settings = Open Settings
