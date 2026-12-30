## Notifications

n1 = Deadlock updated. Mods are back on
    .why = The update removed the mod lines from gameinfo.gi. deadloader added them again.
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
           *[other] Windows couldn’t save files in the folder with deadloader.exe.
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
            [steam] Steam isn’t installed, or Windows doesn’t know how to open Steam links.
           *[other] Steam or Deadlock isn’t installed, or the game folder was moved.
        }
    .todo =
        { $reason ->
            [steam] Open Steam yourself and continue there.
           *[other] Choose the game folder yourself.
        }
e3 = Another program changed gameinfo.gi.
    .why = The file doesn’t match the original. Deadlock Mod Manager often does this. deadloader won’t overwrite another program’s changes.
    .todo = Verify the game files in Steam. deadloader then adds its lines.
e4 = The catalog is unavailable.
    .why = GameBanana changed how its catalog works, and this version of deadloader can’t read it. Your library and profiles still work.
    .todo = Check for a deadloader update, or try again later.
e5 = GameBanana is busy.
    .why =
        { $reason ->
            [rate_limited] Too many requests in a short time.
            [server] GameBanana’s server reported an error.
            [not_working] GameBanana isn’t working properly right now.
           *[other] Too many requests, or a server error.
        }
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
        [gave_up] The mod didn’t download.
       *[other] Download failed.
    }
    .why =
        { $reason ->
            [local_mode] Local mode is on and deadloader doesn’t go online.
            [dns] The download server’s address wasn’t found.
            [connect] deadloader couldn’t connect to the download server.
            [tls] A secure connection to the download server couldn’t be set up.
            [timeout] The server took too long to respond.
            [connection_lost] The connection was lost.
            [http_status] The server answered with an error (HTTP { $status }).
            [gave_up] { "" }
           *[other] The download was interrupted.
        }
    .todo =
        { $reason ->
            [local_mode] Turn on the catalog in Settings to download mods.
            [gave_up] Check your internet connection and try again.
           *[other] It resumes from where it stopped.
        }
e7 = The downloaded file is damaged.
    .why =
        { $reason ->
            [size] Its size doesn’t match the one GameBanana lists.
           *[checksum] Its checksum doesn’t match the one GameBanana lists.
        }
    .todo = Download it again.
e8 = The archive can’t be unpacked.
    .why =
        { $reason ->
            [not_an_archive] The file isn’t a zip, 7z or RAR archive. The download may be incomplete.
            [damaged] The archive is damaged.
            [encrypted] The archive is protected with a password.
            [unsupported] It uses a compression method deadloader can’t read.
            [not_a_vpk] { $entry } isn’t a valid .vpk file.
           *[other] It’s damaged or uses an unsupported format.
        }
    .todo = Try another file of this mod, or report the problem to its author.
e9 = The archive is too large to unpack safely.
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
            [ratio] { $entry } is compressed more than { $limit } times, which is typical of a malicious archive.
            [memory] Unpacking it needs { $needed } of memory. The limit is { $limit }.
           *[other] It goes over one of the safety limits for archives.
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
e11 = Can’t unpack RAR archives on this PC.
    .why = Windows’ built-in tool can’t read this RAR, and neither 7-Zip nor WinRAR was found.
    .todo = Install 7-Zip (it’s free) and try again. The downloaded file is kept.
e12 = Not enough disk space.
    .why =
        { $reason ->
            [space] { $needed } is needed and only { $available } is free.
           *[full] The disk is full.
        }
    .todo = Free some space or delete old mod versions in Library, then try again.
e13 = Changes can’t be applied while Deadlock is running.
    .why = Windows locks the game’s files while it runs.
    .todo = Close Deadlock. deadloader applies the changes right after.
e14 = A mod file is missing or damaged in the library.
    .why = It was changed or deleted outside deadloader.
    .todo = Delete the mod and install it again.
e15 = Couldn’t open the link.
    .why = No default browser is set in Windows.
    .todo = Copy the link and open it yourself.
e16 = Request blocked.
    .why =
        { $reason ->
            [not_https] The server redirected to an address without HTTPS. deadloader doesn’t follow those.
            [bad_redirect] The server sent a redirect deadloader can’t follow.
            [too_many_redirects] The server redirected too many times.
           *[not_listed] { $host } isn’t on the list of allowed hosts, so deadloader didn’t connect to it.
        }
    .todo =
        { $reason ->
            [not_listed] If you trust this host, allow it in Settings → Advanced. Otherwise you can ignore this.
           *[not_https] Try again later.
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
           *[other] Windows couldn’t change the files.
        }
    .todo = Close other programs and try again.
e19 = The image couldn’t be loaded.
    .why =
        { $reason ->
            [no_response] The host didn’t respond.
            [not_an_image] The file isn’t an image.
            [too_large] The image is too large.
           *[other] The host didn’t send a usable image.
        }
    .todo = The placeholder stays. You can try again.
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
    .why = Windows doesn’t allow it as a file name. Examples: CON, a dot at the end, or any of \ / : * ? " < > |.
    .todo = Choose another name.
e23 = deadloader can’t read its file { $file }.
    .why =
        { $reason ->
            [damaged_at] The file is damaged (line { $line }, column { $column }).
            [damaged] The file is damaged.
            [newer] It was made by a newer version of deadloader.
           *[invalid] Its contents aren’t what deadloader expects.
        }
    .todo =
        { $kind ->
            [settings] The default settings are used for now. The file is left as it is.
            [manifest] Restore manifest.json.bak, or update deadloader.
           *[other] Restore the file from a backup, or update deadloader.
        }
e24 = The file is no longer on GameBanana.
    .why = The author removed or replaced it.
    .todo = Open the mod page to choose another file, or check the mod for updates.
e25 = GameBanana refused the request.
    .why = The server answered with code { $status }. This is usually temporary.
    .todo = Try again later. If it keeps happening, report it on deadloader’s GitHub page.
e26 = The camera of this skin could not be repaired.
    .why =
        { $reason ->
            [unsupported] Its hero model is stored in a way deadloader does not rewrite, so nothing was changed.
            [nothing] deadloader found no hero model with the old camera in the file.
            [unreadable] The file in the library could not be read.
           *[not_repaired] The corrected copy still had the old camera, so deadloader discarded it.
        }
    .todo = Update the mod if its author has a newer version, or leave it off. The original file was not changed.
e27 = The mod didn’t download.
    .why = This file isn’t available on GameBanana right now.
    .todo = Try again later or pick another file on the mod’s page.
internal = Something went wrong inside deadloader.
    .why = This is a bug in deadloader. You did nothing wrong.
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
