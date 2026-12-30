# The Library (S4): header, states, list, mod details, overlaps (C1), deleting (D6).
library-title = Library
library-total =
    { $count ->
        [one] { $count } mod
       *[other] { $count } mods
    }, { $size } on disk
library-loading = Reading your library…
library-filter-all = All
library-filter-updates = With an update
library-filter-overlaps = Overlapping
library-section-on = On in profile { $name }
library-section-on-hint = The higher a mod, the more it counts
library-section-off = Off
library-section-off-hint = By name
library-join = { $first }, { $next }
library-row-variant = variant { $name }
library-covers = Covers { $name }
library-covers-more = Covers { $name } and { $more } more
library-covered = Covered by { $name }
library-covered-more = Covered by { $name } and { $more } more
library-note-damaged = Files damaged
library-note-camera = The camera may go wrong in the game
library-already-top = It’s at the very top already
library-already-bottom = It’s the last one already
library-profile-empty-title = No mods in profile { $name } yet
library-profile-empty-text = Turn something on in the list below, or find something new in the catalog.
library-profile-empty-local = Turn something on in the list below.
library-not-checked = Updates not checked yet
library-checked-today = Updates checked today at { $time }
library-checked-on = Updates checked on { $date }
library-add-disk = Add from your PC
library-add-title = Add mods from your PC
library-add-filter = Mod files
library-added =
    { $count ->
        [one] { $count } mod added to your library
       *[other] { $count } mods added to your library
    }
library-check = Check for updates
library-checking = Checking…
library-update-all = Update all
library-review = Review
library-undo = Undo
library-cancel = Cancel
library-missing-what = Deadlock wasn’t found
library-missing-why = Steam or Deadlock may not be installed, or the game folder moved. Your library still works. Apply and Play come back once the game folder is found.
library-choose-folder = Choose game folder
library-search-again = Search again
library-gameinfo-reset-title = Deadlock updated. Mods are off
library-gameinfo-reset-text = The update removed the mod lines from gameinfo.gi. Deadlock starts without mods until you press Fix now.
library-gameinfo-fix-now = Fix now
library-pending = Pending changes
library-applying-what = Applying profile { $name }…
library-applying-why = You can keep browsing. Play is back when this finishes.
library-applying-step = Step { $done } of { $total }
library-applying-linked =
    { $count ->
        [one] { $count } file linked
       *[other] { $count } files linked
    }
library-applying-copied =
    { $count ->
        [one] { $count } file copied
       *[other] { $count } files copied
    }
library-applying-both =
    { $linked ->
        [one] { $linked } file linked
       *[other] { $linked } files linked
    }, { $copied } copied
library-applying-left-seconds = About { $seconds } s left
library-applying-left-minutes = About { $minutes } min { $seconds } s left
library-show = Show
library-search = Find a mod
library-search-clear = Clear search
library-reorder-hint = Reorder: drag the handle, or focus it and press Space
library-toggle = { $name } enabled
library-toggle-missing = Deadlock wasn’t found. Choose the game folder to apply changes
library-grip = Reorder { $name }, position { $position } of { $total }
library-more = More actions for { $name }
library-live-picked = { $name } picked up, position { $position } of { $total }. ↑ ↓ move it, Space drops, Esc cancels.
library-live-moved = { $name }, position { $position } of { $total }.
library-live-moved-grabbed = { $name }, position { $position } of { $total }. Space drops, Esc cancels.
library-live-dropped = { $name } dropped at position { $position } of { $total }.
library-live-back = { $name } is back at position { $position } of { $total }.
library-live-drag = Release to drop { $name } above { $above }, at position { $position } of { $total }.
library-unknown-author = Unknown author
library-gamebanana = GameBanana
library-variants = Variants
library-active = Active
library-from = from { $archive }
library-toast-enabled = { $name } enabled
library-toast-disabled = { $name } disabled
library-toast-variant = { $name } switched to { $variant }
library-empty-title = Your library is empty
library-empty-text = Install mods from the catalog, or add .vpk, .zip, .7z or .rar files from your PC. You can also drop files onto this window.
library-empty-local-text = The catalog is off in local mode. Add .vpk, .zip, .7z or .rar files from your PC, or drop them onto this window.
library-browse = Browse catalog
library-no-match-title = Nothing found
library-no-match-text = Try another word or another filter.

## Mod details
library-open-mod-page = Mod page
library-close-details = Close details
library-is-on = On
library-place = , number { $place } in the order
library-is-off = Off
library-files-together = They change different things, so they work together.
library-delete-file = Delete this file
library-up-to-date = { $version }, nothing newer yet
library-others = Other mods
library-no-overlaps = Overlaps with none of them
library-show-overlaps = Show overlaps
library-overlaps = Overlaps
library-close-overlaps = Close overlaps
library-no-overlaps-title = No overlaps
library-move-top = Move to the very top
library-move-up = Move up
library-move-down = Move down
library-version = Version
library-no-version = No version given
library-imported = Added from your PC
library-newer-in-library = A newer version is in the library.
library-switch-to = Switch to
library-delete-old = Delete old versions
library-older =
    { $count ->
        [one] { $count } older version kept · { $size }
       *[other] { $count } older versions kept · { $size }
    }
library-files = Files of this mod
library-linked = In the game folder · no extra disk space
library-copied = Copied · { $size } more disk space
library-not-in-game = Not in the game folder
library-local-mod = Local mod
library-name = Name in your library
library-rename = Rename
library-link-label = GameBanana page
library-link-hint = Paste the mod’s address to check it for updates.
library-link = Link
library-link-done = Linked: { $matched } of { $total } files found on the page.
library-link-not-a-page = This isn’t a GameBanana mod page. Paste an address like gamebanana.com/mods/123456.
library-link-removed = This mod is no longer on GameBanana.
library-link-failed = The page couldn’t be read. Check the address and try again.
library-imported-from = Imported from
library-delete-mod = Delete mod
library-open-folder = Open folder

## Overlaps (C1)
library-conflicts-sub = Two enabled mods change the same game files. The one higher in the list wins.
library-wins = Wins
library-loses = Loses
library-off = Off
library-in-use = In use
library-conflict-text =
    { $count ->
        [one] Both change { $count } file. The game uses { $winner }’s version. { $loser }’s copy isn’t used.
       *[other] Both change { $count } files. The game uses { $winner }’s versions. { $loser }’s copies of these files aren’t used.
    }
library-conflict-off =
    { $count ->
        [one] Both change { $count } file. { $off } is off, so the game uses { $other }’s version.
       *[other] Both change { $count } files. { $off } is off, so the game uses { $other }’s versions.
    }
library-files-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
library-show-more = Show { $count } more
library-move-above = Move { $name } above
library-disable = Disable { $name }
library-pick-variant = Pick another variant
library-no-variants = Neither mod has variants
library-done-wins = Done. { $name } now wins
library-done-off = Done. { $off } is off and { $other }’s files are used
library-identical = Identical files don’t count as an overlap and aren’t listed.

## D6 Delete mod
library-d6-title = Delete “{ $name }”?
library-d6-files-title = Delete files of “{ $name }”?
library-d6-what =
    { $count ->
        [one] { $count } file · { $size }.
       *[other] { $count } files · { $size }.
    }
library-d6-profiles =
    { $count ->
        [one] Used in { $count } profile: { $names }. It will be removed from that profile and from the game folder.
       *[other] Used in { $count } profiles: { $names }. It will be removed from them and from the game folder.
    }
library-d6-no-profiles = No profile uses it.
library-d6-where = Delete
library-d6-permanently = Permanently
library-d6-recycle-bin = To the recycle bin
library-d6-permanent-hint = The files are deleted for good. This can’t be undone.
library-d6-bin-hint = You can restore it from the Windows recycle bin.
library-d6-confirm = Delete mod
library-d6-confirm-files = Delete files
library-deleted = { $name } deleted
library-deleted-files =
    { $count ->
        [one] { $count } file of { $name } deleted
       *[other] { $count } files of { $name } deleted
    }

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-camera = Camera
library-camera-old-title = Old camera
library-camera-old-text = This skin was made before the game update of 16 October 2026. With it the camera sits inside the hero and stops following.
library-camera-old-hint = deadloader can make a corrected copy. It takes { $size } more on disk; the original file is kept, and you can go back to it at any time.
library-camera-repair = Repair camera
library-camera-repaired-title = Camera repaired
library-camera-repaired-text = deadloader made a corrected copy of this skin and uses it. The original file is kept as the older version.
library-camera-use-original = Use the original
library-toast-camera-repaired = Camera of { $name } repaired.
library-toast-camera-waits = The repaired file goes into the game when you close Deadlock.
library-toast-camera-original = { $name } uses the original file again.
