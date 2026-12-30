## Notifications

n1 = Deadlock updated. Mods are back on
    .why = Every game update turns mods off. deadloader turned them on again.
n2 = { $name } installed and enabled
n3 =
    { $count ->
        [one] { $count } mod update available
       *[other] { $count } mod updates available
    }
n4 = Deadlock is running
    .why = Your changes are applied when you close the game.
    .pending =
        { $count ->
            [one] { $count } change pending
           *[other] { $count } changes pending
        }
n5 =
    { $reason ->
        [completed] An interrupted change was completed
       *[undone] An interrupted change was undone. Your game folder is as it was
    }
n6 =
    { $count ->
        [one] { $count } file in the mod folder wasn’t added by deadloader
       *[other] { $count } files in the mod folder weren’t added by deadloader
    }
n7 =
    { $when ->
        [today] Offline. Showing the catalog saved at { $saved }
       *[earlier] Offline. Showing the catalog saved on { $saved }
    }
    .why = Downloads resume when you’re back online.
n8 =
    { $count ->
        [one] Profile “{ $name }” applied. { $count } mod enabled
       *[other] Profile “{ $name }” applied. { $count } mods enabled
    }
n9 = deadloader { $version } is available
n10 = Local mode is on
    .why = The catalog is off and deadloader doesn’t go online.
n11 = deadloader and Deadlock are on different drives, so mods are copied
    .why = This takes { $size } more disk space.
n12 =
    { $count ->
        [one] Deadlock closed. { $count } change applied
       *[other] Deadlock closed. { $count } changes applied
    }

## Errors: what happened, why, what to do

e1 = deadloader can’t save its data.
    .why =
        { $reason ->
            [access_denied] Windows doesn’t allow saving files in the folder with deadloader.exe, for example inside Program Files.
            [in_use] Another program, often an antivirus, has one of deadloader’s files open.
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] Close other programs and try again.
           *[other] Move the deadloader folder to a place you can save files in, for example D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam didn’t open.
       *[other] Deadlock wasn’t found.
    }
    .why =
        { $reason ->
            [steam] Steam may not be installed on this PC.
           *[other] Steam or Deadlock isn’t installed, or the game folder was moved.
        }
    .todo =
        { $reason ->
            [steam] Open Steam yourself and continue there.
           *[other] Choose the game folder yourself.
        }
e3 = Another program changed the game file gameinfo.gi.
    .why = Your mods won’t load until the file is restored. Deadlock Mod Manager often changes it.
    .todo = Verify the game files in Steam. deadloader does the rest.
e4 = The catalog can’t be shown.
    .why = Your library and profiles still work.
    .todo = Check for a deadloader update, or try again later.
e5 = GameBanana is having trouble right now.
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader tries again in { $retry_in_s } second.
                   *[other] deadloader tries again in { $retry_in_s } seconds.
                }
           *[later] deadloader tries again in a moment.
        }
e6 =
    { $reason ->
        [local_mode] Local mode is on, so deadloader didn’t go online.
        [download] The mod didn’t download.
       *[other] deadloader couldn’t connect.
    }
    .todo =
        { $reason ->
            [local_mode] Turn on the catalog in Settings to download mods.
           *[other] Check your internet connection and try again.
        }
e7 = The downloaded file is damaged.
    .todo = Download it again.
e8 =
    { $reason ->
        [not_a_vpk] The mod file is damaged.
       *[damaged] The archive can’t be unpacked.
    }
    .why =
        { $reason ->
            [not_an_archive] The file isn’t a zip, 7z or RAR archive.
            [encrypted] It’s protected with a password.
            [unsupported] deadloader can’t open archives of this kind.
            [not_a_vpk] deadloader can’t read { $entry }.
           *[damaged] It seems to be damaged.
        }
    .todo =
        { $reason ->
            [encrypted] Unpack it yourself and add the .vpk file with “Add from your PC”.
            [unsupported] Unpack it yourself and add the .vpk file with “Add from your PC”.
           *[damaged] Try another file of this mod, or let its author know.
        }
e9 =
    { $reason ->
        [ratio] This archive looks unsafe.
       *[other] The archive is too big.
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] It would unpack to { $unpacked }. The limit is { $limit }.
                   *[no] It unpacks to more than { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] It holds { $found } mod file. The limit is { $limit }.
                   *[other] It holds { $found } mod files. The limit is { $limit }.
                }
            [ratio] { $entry } is packed the way harmful archives often are.
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] Try another file of this mod.
            [ratio] Install it only if you trust where it came from. Then raise the limit in Settings → Advanced.
           *[other] If you trust it, raise the limit in Settings → Downloads.
        }
e10 = No mod files in this archive.
    .why =
        { $listing ->
            [files] It has no .vpk files, only { $contents }.
           *[empty] The archive is empty.
        }
    .todo = Try another file of this mod. deadloader installs only .vpk mod files.
e11 = deadloader can’t unpack this RAR archive.
    .todo = Install 7-Zip (it’s free) and try again. The downloaded file is kept.
e12 = Not enough disk space.
    .why =
        { $reason ->
            [space] { $needed } is needed and only { $available } is free.
           *[full] The disk is full.
        }
    .todo = Free some space or delete old mod versions in Library, then try again.
e13 = Changes can’t be applied while Deadlock is running.
    .todo = Close Deadlock. deadloader applies the changes right after.
e14 = A mod file is missing or damaged in the library.
    .todo = Delete the mod and install it again.
e15 = Couldn’t open the link.
    .why = No default browser is set in Windows.
    .todo = Copy the link and open it yourself.
e16 =
    { $reason ->
        [bad_address] GameBanana gave an address that doesn’t work.
       *[not_listed]
            { $site ->
                [named] deadloader didn’t connect to an unknown site, { $host }.
               *[unnamed] deadloader didn’t connect to an unknown site.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Try again later.
           *[not_listed] If you trust it, allow it in Settings → Advanced.
        }
e17 = Couldn’t import the profile.
    .why =
        { $reason ->
            [newer] It was made by a newer version of deadloader.
            [unreadable] The file can’t be read. It may have been moved, deleted or opened by another program.
           *[not_a_profile] The file isn’t a deadloader profile.
        }
    .todo =
        { $reason ->
            [newer] Update deadloader, then import the profile again.
            [unreadable] Check that the file is still there and no other program has it open, then try again.
           *[not_a_profile] Check that you picked the right file.
        }
e18 = Couldn’t change files in the game folder.
    .why =
        { $reason ->
            [access_denied] Windows denied access to the game folder.
            [in_use] A file is in use by another program, such as an antivirus or another mod manager.
           *[other] { "" }
        }
    .todo = Close other programs and try again.
e19 = The image couldn’t be loaded.
    .todo = Try again later.
e20 = Too many mods are enabled.
    .why =
        { $free ->
            [one] The game can load { $free } more mod file. This profile needs { $wanted }.
           *[other] The game can load { $free } more mod files. This profile needs { $wanted }.
        }
    .todo = Disable some mods or pick fewer add-ons.
e21 = A profile named “{ $name }” already exists.
    .why = Capital letters don’t count, so “Main” and “main” are the same name.
    .todo = Choose another name.
e22 = “{ $name }” can’t be used as a profile name.
    .todo = Choose another name, without a dot at the end and without \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader can’t read your settings.
        [manifest] deadloader can’t read your library.
       *[other] deadloader can’t read its file { $file }.
    }
    .why =
        { $reason ->
            [newer] The file was saved by a newer version of deadloader.
           *[damaged] The file { $file } is damaged.
        }
    .todo =
        { $reason ->
            [newer] Update deadloader.
           *[damaged]
                { $kind ->
                    [settings] The default settings are used for now. The file is left as it is.
                    [manifest] If the deadloader-data folder has a file manifest.json.bak, close deadloader, delete manifest.json and rename the .bak file to manifest.json.
                   *[other] If you have a backup, restore the file from it.
                }
        }
e24 = The file is no longer on GameBanana.
    .why = The author removed or replaced it.
    .todo = Open the mod page to choose another file, or check the mod for updates.
e25 = Something went wrong on GameBanana’s side.
    .todo = Try again later. If it keeps happening, report it on deadloader’s GitHub page.
e26 = The camera of this skin couldn’t be repaired.
    .todo = Update the mod if there’s a newer version, or leave it off. The original file hasn’t changed.
e27 = The mod didn’t download.
    .why = This file isn’t available on GameBanana right now.
    .todo = Try again later or pick another file on the mod’s page.
internal = Something went wrong in deadloader.
    .todo = Try again. If it keeps happening, report it and include the log entry from Details.

## Buttons named in the texts above

action-retry = Retry
action-open-release-page = Open release page

## Shared pieces

log-entry = Log entry { $id }
list-more = { $count } more

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
