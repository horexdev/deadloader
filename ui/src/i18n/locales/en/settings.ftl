# Settings (S8) and its dialogs: D7 rollback, D8 delete all data, reset all settings.
settings-title = Settings
settings-nav = Settings sections
settings-reset-nav = Reset all settings…
settings-default = Default: { $value }
settings-restore = Restore default
settings-on = On
settings-off = Off
settings-cancel = Cancel
settings-remove = Remove
settings-remove-item = Remove { $item }
settings-add = Add
settings-open-folder = Open folder
settings-open-folder-at = Open folder: { $path }
settings-copied = Copied to the clipboard
settings-folder = Folder
settings-example = Example:

settings-section-general = General
settings-section-general-lead = Language, start and zoom.
settings-section-game = Game
settings-section-game-lead = Where Deadlock is installed and what deadloader may change there.
settings-section-catalog = Catalog
settings-section-catalog-lead = The GameBanana catalog, sensitive content, images and links.
settings-section-library = Library
settings-section-library-lead = Mod updates, deleting mods and old versions.
settings-section-downloads = Downloads
settings-section-downloads-lead = Download queue, archives and unpacking.
settings-section-network = Network
settings-section-network-lead = Requests, timeouts and proxy.
settings-section-cache = Cache
settings-section-cache-lead = Thumbnails and catalog pages saved on this PC.
settings-section-logs = Logs
settings-section-logs-lead = What Activity keeps, and for how long.
settings-section-advanced = Advanced
settings-section-advanced-lead = Settings files and extra allowed hosts.
settings-section-about = About deadloader
settings-section-about-lead = Version, licence, how to check this download, and where your data is.

# General
settings-general-group = Language and start
settings-language = Language
settings-language-help = System language: the Windows display language if deadloader has it, otherwise English.
settings-language-system = System language ({ $language })
settings-startup-profile = Startup profile
settings-startup-profile-help = The profile selected when deadloader starts. It isn’t applied until you press Apply or Play.
settings-startup-last = Last selected ({ $name })
settings-startup-last-plain = Last selected
settings-app-updates = Check for deadloader updates at start
settings-app-updates-help = Once per start, deadloader asks GitHub (api.github.com) whether a newer version exists. You update by hand.
settings-app-updates-local = Unavailable in local mode, where deadloader doesn’t go online. Turn on the catalog in Settings → Catalog to use this.
settings-zoom = Zoom
settings-zoom-keys-1 = Also with Ctrl + mouse wheel,
settings-zoom-keys-2 = and
settings-zoom-keys-3 = to reset.
settings-ctrl = Ctrl
settings-percent = { $value }%

# Game
settings-installs-group = Game folders
settings-installs-lead = deadloader finds Deadlock’s folders in Steam by itself. Each profile uses one game folder. You change that in Profiles.
settings-install-library = Steam library { $library }
settings-install-build = build { $build }
settings-install-used =
    { $count ->
        [0] not used by any profile
        [one] used by 1 profile: { $names }
       *[other] used by { $count } profiles: { $names }
    }
settings-install-selected = { $name } (selected)
settings-install-applied = { $name } (applied there)
settings-install-steam = Found in Steam
settings-install-manual = Added manually
settings-install-known = deadloader’s files are still there
settings-install-manual-meta = Added manually
settings-gi-ours = gameinfo.gi: OK, deadloader’s lines are there
settings-gi-wait = gameinfo.gi: set up when a profile uses it
settings-gi-rolled = gameinfo.gi: original. Apply adds deadloader’s lines again
settings-gi-foreign = gameinfo.gi: changed by another program
settings-gi-missing = gameinfo.gi: not found. The folder may have moved
settings-installs-none = No game folder found yet.
settings-add-manual = Add manually…
settings-add-manual-hint = Choose a game folder deadloader didn’t find.
settings-add-manual-title = Choose the game folder
settings-install-added = Game folder added
settings-install-removed = Game folder removed from the list
settings-install-removed-text = Nothing in that folder was changed.
settings-gameinfo-group = After game updates
settings-autofix = Fix gameinfo.gi automatically
settings-autofix-help = Deadlock updates remove the mod lines from gameinfo.gi. When this is on, deadloader backs up the file, adds the lines back and tells you. When it’s off, you’re asked first.
settings-danger-group = Undo and remove
settings-rollback = Roll back the game folder of the selected profile
settings-rollback-help = Removes the { $files } mod files deadloader added to the game folder of { $profile } ({ $drive }) and its lines in gameinfo.gi. Your library and profiles stay. Apply brings it all back.
settings-rollback-help-others = Other game folders aren’t touched. To roll one back, select a profile that uses it.
settings-rollback-nothing = Nothing to roll back on { $drive }. deadloader has no files there now.
settings-rollback-no-game = Deadlock wasn’t found, so there is no game folder to roll back.
settings-rollback-button = Roll back…
settings-rolled-title = Game folder on { $drive } rolled back
settings-rolled-text =
    { $foreign ->
        [0] On { $drive }, { $files } mod files and deadloader’s lines in gameinfo.gi were removed. Your library and profiles are kept. Apply or Play brings the mods back.
       *[other] On { $drive }, { $files } mod files, deadloader’s lines in gameinfo.gi and { $foreign } other files were removed. Your library and profiles are kept. Apply or Play brings the mods back.
    }
settings-wipe = Delete all deadloader data
settings-wipe-help = Deletes the library, profiles, logs, cache and settings ({ $size }), then closes deadloader. deadloader.exe stays. Delete it yourself afterwards.
settings-wipe-button = Delete all data…

# Catalog
settings-catalog-group = GameBanana catalog
settings-catalog = Use the catalog
settings-catalog-help-on = Browse and install mods from GameBanana. Every request is listed in Activity. Off means local mode.
settings-catalog-help-off = Off (local mode): deadloader doesn’t go online. You can still add mods from your PC.
settings-consent-title = One step first
settings-consent-text = Before the catalog turns on, you see which hosts deadloader contacts and GameBanana’s terms.
settings-consent-go = Review and turn on
settings-local-on = Local mode is on
settings-local-on-text = The catalog is off and deadloader doesn’t go online.
settings-ttl = Reuse loaded catalog pages for
settings-ttl-help = Within this time, going back to a page doesn’t ask GameBanana again.
settings-minutes = { $count } min
settings-hours = { $count } h
settings-prefetch = Load the next page in advance
settings-prefetch-help = After you scroll through about 70% of the results, the next ones load so the grid keeps going.
settings-nsfw-group = Sensitive content
settings-nsfw = Mods with content ratings (NSFW)
settings-nsfw-help = Hidden: not shown. Blurred: a blurred picture labelled “Sensitive content” that you click to reveal. Shown: no blur.
settings-nsfw-age-done = Age confirmed on { $date }.
settings-nsfw-age-ask = Leaving Hidden asks you to confirm your age once.
settings-nsfw-hidden = Hidden
settings-nsfw-blurred = Blurred
settings-nsfw-shown = Shown
settings-images-group = Images and links
settings-description-images = Images in mod descriptions
settings-description-images-help = They come from hosts other than GameBanana, for example i.imgur.com. On click: a placeholder until you click it.
settings-images-click = On click
settings-images-always = Always
settings-prechecked = Pre-tick “Always allow images from this host”
settings-prechecked-help = In the dialog shown the first time a description image comes from a new host.
settings-hosts = Allowed image hosts
settings-hosts-help = Images from these hosts load without asking. In Activity their requests are marked “allowed image host”.
settings-hosts-built-in = Built-in
settings-hosts-none = No hosts added. You’re asked about every new host.
settings-host-removed = Removed { $host }
settings-host-removed-text = Images from it ask again before loading.
settings-undo = Undo
settings-links = External links
settings-links-help = Links open in your default browser. Ask first shows the full address before it opens.
settings-links-ask = Ask first
settings-links-open = Open immediately

# Library
settings-updates-group = Mod updates
settings-check-updates = Check for mod updates at start
settings-check-updates-help = Compares your GameBanana mods with the catalog. Doesn’t run in local mode.
settings-disk-group = Deleting and old versions
settings-deletion = When you delete a mod
settings-deletion-help = You can choose differently in the delete dialog each time.
settings-deletion-permanent = Permanently
settings-deletion-bin = To the recycle bin
settings-old-versions = Old versions
settings-old-versions-help = Every downloaded version is kept so you can go back. Delete old versions of a mod in its details.
settings-old-keep-all = Keep all

# Downloads
settings-queue-group = Queue
settings-parallel = Parallel downloads
settings-parallel-help = More at once finishes the queue sooner, but each file downloads slower.
settings-speed = Speed limit
settings-speed-help = Applies to mod downloads. The catalog and thumbnails aren’t limited.
settings-speed-none = No limit
settings-speed-value = { $value } MB/s
settings-keep-archives = Keep archives after install
settings-keep-archives-help = Off: the .zip, .7z or .rar file is deleted once its .vpk files are in the library.
settings-unpack-group = Unpacking
settings-limits = Limits for unpacking
settings-limits-help = Protects against archives that unpack to something huge. If an archive you trust is refused, raise the limit.
settings-limits-default = 2 GB · 20× · 256
settings-limit-size = Unpacked size
settings-limit-ratio = Compression ratio
settings-limit-files = Mod files per archive
settings-unit-gb = GB
settings-unit-x = ×
settings-unit-files = files
settings-unit-s = s
settings-number-error = { $field }: enter a whole number from { $min } to { $max }. The previous value stays in use until then.

# Network
settings-network-local = Local mode is on
settings-network-local-text = deadloader doesn’t go online. These settings apply once the catalog is on.
settings-requests-group = Requests to GameBanana
settings-api-parallel = Parallel catalog requests
settings-api-parallel-help = Requests to GameBanana’s API at the same time. Images and downloads are counted separately.
settings-timeouts = Timeouts
settings-timeouts-help = Connect: give up when no connection is made in this time. Response: give up when the server stops sending.
settings-timeouts-default = 10 s · 30 s
settings-timeout-connect = Connect
settings-timeout-read = Response
settings-retries = Retries
settings-retries-help = How many times a failed request is repeated, with growing pauses, before you see an error.
settings-connection-group = Connection
settings-proxy = Proxy
settings-proxy-help = None: direct connection. System: the proxy set in Windows. Manual: enter it below.
settings-proxy-none = None
settings-proxy-system = System
settings-proxy-manual = Manual
settings-proxy-host = Address
settings-proxy-port = Port
settings-proxy-hint = HTTP proxy. Only deadloader’s own requests go through it.
settings-proxy-invalid = Enter a host name or address without a user name or password, for example proxy.example.com.

# Cache
settings-thumbs-group = Thumbnails and catalog pages
settings-cache-limit = Cache limit
settings-cache-limit-help = When the cache is full, the thumbnails you haven’t seen for the longest time go first.
settings-size-mb = { $value } MB
settings-size-gb = { $value } GB
settings-cache-now = Current size
settings-cache-breakdown = { $thumbnails } thumbnails · { $pages } catalog pages
settings-cache-empty = Empty. Nothing is cached yet.
settings-cache-used = { $used } of { $limit }
settings-cache-clear = Clear cache
settings-cache-cleared = Cache cleared and { $size } freed. Thumbnails load again when you need them.
settings-cache-cleared-partly = { $failed } files were in use and stay until the next clear.

# Logs
settings-keep-group = How long logs are kept
settings-log-days = Keep logs for
settings-log-days-help = Older entries are deleted when deadloader starts.
settings-days = { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
settings-year = 1 year
settings-log-size = Maximum size
settings-log-size-help = Above this size the oldest log files are deleted first.
settings-privacy-group = Privacy
settings-mask = Hide your Windows user name
settings-mask-help = Paths in logs show { $masked } instead of your name, which is safer when you share a log.
settings-logs-folder-group = Logs folder
settings-logs-folder = Where the logs are
settings-logs-now = { $size } · { $files } files · oldest from { $date }
settings-open-logs = Open logs folder

# Advanced
settings-advanced-warning = For experienced users
settings-advanced-warning-text = A mistake here can change how deadloader behaves. The file is checked before saving, and the previous version is kept as a backup.
settings-files-group = Edit the settings files
settings-file-settings = Settings
settings-file-manifest = Game folder manifest
settings-file-label = File to edit
settings-file-settings-lead = Everything on these pages, as one file. Changes here appear on the pages after saving.
settings-file-manifest-lead = The list of what deadloader put into the game folder. Roll back relies on it, and a wrong entry can leave files behind.
settings-json-error = This isn’t valid JSON, so it wasn’t saved.
settings-json-where = Line { $line }, column { $column }: something is missing or extra here or just before it, often a comma or a quotation mark.
settings-json-fix = Fix that spot and save again. Until then deadloader keeps using the current file.
settings-json-refused = These values can’t be used, so nothing was saved.
settings-json-newer = This file was made by a newer deadloader (format { $found }, and this version reads up to { $supported }), so it wasn’t saved.
settings-json-invalid = This isn’t a file deadloader can use, so it wasn’t saved.
settings-json-details = Details
settings-problem-unknown-field = { $path }: not a setting of this version.
settings-problem-invalid-value = { $path }: this value can’t be used here.
settings-problem-out-of-range = { $path }: { $found } is outside { $min }–{ $max }.
settings-problem-invalid-entry = { $path }: “{ $entry }” isn’t valid here.
settings-problem-duplicate-entry = { $path }: “{ $entry }” is listed twice.
settings-problem-needs-age = { $path }: showing NSFW content needs the age confirmation first (Settings → Catalog).
settings-problem-local-mode = { $path }: unavailable in local mode.
settings-json-idle = Checked when you save.
settings-json-unsaved = Unsaved edits. They are kept until you close deadloader.
settings-json-saved = Valid and saved. Previous version kept as { $backup }.
settings-json-saved-plain = Valid and saved.
settings-json-save = Check and save
settings-json-discard = Discard my edits
settings-json-backup = Before saving, the previous file is kept as a backup. The last 10 stay.
settings-domains-group = Additional allowed hosts
settings-domains-lead = If a download was blocked because it moved to a host other than GameBanana, you can allow that host here. Activity marks its requests “user-added”.
settings-domains-built-in = Built-in:
settings-domain-user = user-added
settings-domains-none = No additional hosts.
settings-domain-add = Add a host
settings-domain-hint = Host name only, for example files.example.com.
settings-domain-empty = Enter a host name first, for example files.example.com.
settings-domain-not-host = Enter the host name only, without https:// or a path. For example files.example.com.
settings-domain-invalid = “{ $host }” isn’t a host name. Check the spelling, for example files.example.com.
settings-domain-built-in = { $host } is built in and always allowed.
settings-domain-listed = { $host } is already in the list.

# About
settings-version = version { $version }
settings-commit = Build from commit
settings-commit-local = Local build, not built by GitHub Actions
settings-copy-commit = Copy commit id
settings-release-page = Release page
settings-licence-group = Licence
settings-licence-help = deadloader is free software: you may use, study, share and change it under the GPL-3. It comes with no warranty.
settings-read-licence = Read the licence
settings-source = Source code
settings-verify-group = How to verify this download
settings-verify-lead = Two independent checks that this deadloader.exe is the one published on GitHub.
settings-verify-hash = Compare the SHA-256 checksum
settings-verify-hash-help = It must match the checksum on the release page. A modified copy could show a false value here, so also compute it yourself:
settings-verify-hash-cmd = In PowerShell, in the folder of the exe:
settings-verify-attest = Check the build attestation
settings-verify-attest-help = Proves that GitHub Actions built this file from the published source. Needs the GitHub CLI:
settings-copy-hash = Copy checksum
settings-copy-command = Copy command
settings-unsigned = deadloader.exe isn’t code-signed
settings-unsigned-text = Windows SmartScreen may say “Windows protected your PC” on first start. The two checks above are how you confirm the file is genuine.
settings-webview-group = Window engine
settings-webview-help = The window uses WebView2, which comes with Windows and is updated by Windows. deadloader turns off:
settings-webview-off-1 = DNS-over-HTTPS lookups
settings-webview-off-2 = Microsoft account sign-in inside the window
settings-webview-off-3 = SmartScreen
settings-webview-off-4 = Background networking and component updates
settings-webview-off-5 = Form-autofill server calls
settings-webview-off-6 = Error reports to Microsoft (domain reliability)
settings-webview-no-route = deadloader also blocks the window’s own internet access.
settings-webview-unknown = version unknown
settings-data-group = Your data
settings-data-folder = Data folder
settings-data-folder-help = Everything deadloader keeps is in this one folder next to the exe.
settings-notice = First-run notice
settings-notice-help = Version { $version }, accepted on { $date } in { $language }. Your choices: catalog { $catalog }, update check { $updates }.
settings-notice-none = Not acknowledged yet.
settings-notice-again = Read it again

# D7
settings-d7-title = Roll back the game folder on { $drive }?
settings-d7-from =
    { $others ->
        [0] The game folder of the selected profile { $profile }. deadloader removes from
       *[other] The game folder of the selected profile { $profile } (also used by { $others }). deadloader removes from
    }
settings-d7-files =
    { $count ->
        [one] 1 mod file it added in
       *[other] { $count } mod files it added in
    }
settings-d7-line = Its lines in gameinfo.gi
settings-d7-line-why = (the file goes back to how Steam installed it)
settings-d7-stays = Stays as it is:
settings-d7-library = Your library: { $mods } mods, { $size }
settings-d7-profiles =
    { $count ->
        [one] Your profile: { $names }
       *[other] Your { $count } profiles: { $names }
    }
settings-d7-other = The game folder on { $path } ({ $profile }) isn’t touched. To roll it back, select a profile that uses it and roll back again.
settings-d7-other-plain = The game folder on { $path } isn’t touched.
settings-d7-back = Apply or Play brings everything back.
settings-d7-foreign =
    { $count ->
        [one] Also remove 1 other file from the mod folder
       *[other] Also remove { $count } other files from the mod folder
    }
settings-d7-foreign-why = from another program or a manual install. They are deleted for good, and deadloader can’t bring them back.
settings-d7-confirm = Roll back
settings-d7-confirm-foreign =
    { $count ->
        [one] Roll back and delete 1 file
       *[other] Roll back and delete { $count } files
    }

# D8
settings-d8-title = Delete all deadloader data?
settings-d8-from = deadloader deletes everything in
settings-d8-from-2 = and then closes.
settings-d8-what = What
settings-d8-contains = Contains
settings-d8-size = Size
settings-d8-total = Total
settings-d8-library = Library
settings-d8-library-has = { $mods } mods, { $files } files
settings-d8-profiles = Profiles
settings-d8-logs = Logs
settings-d8-logs-has = { $files } files, since { $date }
settings-d8-logs-none = no log files
settings-d8-cache = Cache
settings-d8-cache-has = thumbnails and catalog pages
settings-d8-settings = Settings
settings-d8-settings-has =
    { $backups ->
        [0] settings.json
        [one] incl. 1 backup
       *[other] incl. { $backups } backups
    }
settings-d8-other = Other
settings-d8-other-has = partial downloads, gameinfo.gi backups, the window engine’s data
settings-d8-exe = Not deleted: deadloader.exe. Delete it yourself if you no longer need it.
settings-d8-rollback = First roll back every game folder deadloader uses (recommended)
settings-d8-rollback-why = Removes deadloader’s mod files and its lines in gameinfo.gi from every game folder before deleting. Other files in the mod folder stay.
settings-d8-rollback-off = Not ticked: deadloader’s mod files stay in the game folders and Deadlock keeps loading them. You would have to remove them by hand.
settings-d8-type-1 = To confirm, type
settings-d8-type-2 = { "" }
settings-d8-word = delete
settings-d8-hint = The delete button unlocks when the word matches.
settings-d8-hint-ok = Confirmed. This can’t be undone.
settings-d8-type-first = Type “{ $word }” first
settings-d8-deleting = Deleting…
settings-still-working = Still working. This closes by itself when it’s done.
settings-d8-confirm = Delete and close
settings-d8-confirm-rollback = Roll back, delete and close

# Reset
settings-reset-title = Reset all settings?
settings-reset-body = Every setting goes back to its default, including allowed image hosts and additional hosts.
settings-reset-keeps = Your library, profiles and logs aren’t touched, and the game folder stays as it is.
settings-reset-backup = A backup of the current settings is kept as settings.json.bak-…
settings-reset-confirm = Reset settings
settings-reset-done = All settings reset to their defaults
settings-reset-done-text = Backup: { $backup }
