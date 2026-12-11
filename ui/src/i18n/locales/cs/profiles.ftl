# Profiles (S5): the list, its dialogs (new, delete, game installation, D9), the import errors and the sidebar switcher.
profiles-title = Profily
profiles-count =
    { $count ->
        [one] { $count } profil
        [few] { $count } profily
        [many] { $count } profilu
       *[other] { $count } profilů
    }
profiles-in-game = Teď ve hře: { $list }
profiles-in-game-item = „{ $name }“ na { $drive }
profiles-in-game-none = Teď ve hře není žádný profil.
profiles-import = Importovat…
profiles-import-title = Importovat profil ze souboru .json
profiles-import-dialog = Importovat profil
profiles-export-dialog = Exportovat profil
profiles-file-filter = Profily programu deadloader
profiles-new = Nový profil
profiles-selected = Vybraný
profiles-applied = Použitý
profiles-not-applied = Zatím nepoužitý
profiles-selected-title = Profil, který upravujete v Knihovně a se kterým hrajete
profiles-pending-title = Použít nebo Hrát ho vloží do složky hry
profiles-applied-title = Jeho soubory jsou teď ve složce hry na { $drive }
profiles-select = Vybrat
profiles-select-of = Vybrat „{ $name }“
profiles-more-of = Další akce pro „{ $name }“
profiles-rename = Přejmenovat
profiles-duplicate = Duplikovat
profiles-export = Exportovat do souboru…
profiles-change-installation = Změnit složku hry…
profiles-delete-confirm = Smazat…
profiles-delete-last = deadloader potřebuje alespoň jeden profil.
profiles-name-label = Název profilu
profiles-save = Uložit
profiles-cancel = Zrušit
profiles-close-esc = Zavřít (Esc)
profiles-rename-hint = Enter uloží · Esc zruší
profiles-name-empty = Zadejte název profilu.
profiles-mods =
    { $count ->
        [one] { $count } zapnutý mod
        [few] { $count } zapnuté mody
        [many] { $count } zapnutého modu
       *[other] { $count } zapnutých modů
    }
profiles-mods-none = Žádný zapnutý mod
profiles-applied-when = Použito { $when }
profiles-last-applied = Naposledy použito { $when }
profiles-never-applied = Nikdy nepoužito
profiles-just-now = právě teď
profiles-preview-empty = Vyberte tento profil a pak pro něj zapněte mody v Knihovně.
profiles-footnote = Profil je seznam zapnutých modů s jejich pořadím, variantami a verzemi. Výběr nic nestahuje ani nemaže. Použít mění jen soubory, které se liší.
profiles-copy-name = { $name } (kopie)
profiles-copy-name-n = { $name } (kopie { $number })
profiles-new-title = Nový profil
profiles-start-with = Začít s
profiles-empty = Prázdný
profiles-empty-hint = Žádný zapnutý mod. Vyberte je potom v Knihovně.
profiles-copy-of = Kopie „{ $name }“
profiles-copy-hint = { $mods }, se stejným pořadím, variantami a verzemi.
profiles-installation = Složka hry
profiles-installation-hint = Stejná jako u „{ $name }“. Později ji můžete změnit v nabídce profilu.
profiles-new-note = Vytvoření profilu ho nevybere ani nepoužije. Hra se nezmění.
profiles-create = Vytvořit profil
profiles-pending-what = Profil „{ $name }“ zatím není ve hře
profiles-pending-why-other = Složka hry na { $drive } stále obsahuje „{ $other }“. Použijte tento profil teď, nebo stiskněte Hrát. Profil se použije a hra se spustí.
profiles-pending-why-empty = Složka hry na { $drive } teď nemá žádné mody z programu deadloader. Použijte tento profil teď, nebo stiskněte Hrát. Profil se použije a hra se spustí.
profiles-keep = Ponechat „{ $name }“
profiles-apply = Použít „{ $name }“
profiles-other-what = „{ $name }“ používá jinou složku hry
profiles-other-why = Použít a Hrát používají { $path }. Hra na { $drive } si ponechá „{ $other }“.
profiles-other-why-empty = Použít a Hrát používají { $path }. Hra na { $drive } se nezmění.
profiles-delete-title = Smazat profil „{ $name }“?
profiles-delete-applied =
    { $count ->
        [one] „{ $name }“ je teď ve hře. deadloader odebere jeho { $count } mod ze složky hry:
        [few] „{ $name }“ je teď ve hře. deadloader odebere jeho { $count } mody ze složky hry:
        [many] „{ $name }“ je teď ve hře. deadloader odebere jeho { $count } modu ze složky hry:
       *[other] „{ $name }“ je teď ve hře. deadloader odebere jeho { $count } modů ze složky hry:
    }
profiles-delete-applied-empty = „{ $name }“ je teď ve hře, ale nemá žádné mody, takže se složka hry nezmění.
profiles-delete-stay = Mody zůstanou ve vaší knihovně a ve vašich ostatních profilech. Deadlock se spouští bez modů, dokud na tuto složku hry nepoužijete jiný profil.
profiles-delete-next = „{ $name }“ se stane vybraným profilem. Použije se až po stisknutí Použít nebo Hrát.
profiles-delete-undoable = Tuto akci nelze vrátit. Chcete-li si ponechat kopii, profil nejdřív exportujte.
profiles-delete-not-applied = „{ $name }“ teď ve hře není, takže se složka hry nezmění.
profiles-delete-undo-soon = Smazání lze několik sekund poté vrátit. Chcete-li si ponechat kopii, profil nejdřív exportujte.
profiles-export-first = Nejdřív exportovat
profiles-delete-profile = Smazat profil
profiles-installation-title = Složka hry pro „{ $name }“
profiles-installation-lead = Vyberte složku hry, na kterou se tento profil používá.
profiles-used-by =
    { $count ->
        [one] používá { $count } profil
        [few] používají { $count } profily
        [many] používá { $count } profilu
       *[other] používá { $count } profilů
    }
profiles-used-by-none = nepoužívá žádný profil
profiles-installation-applied = „{ $name }“ je teď ve hře na { $drive }. Jeho soubory tam zůstanou, dokud na { $drive } nepoužijete jiný profil.
profiles-installation-not-applied = Žádná složka hry se nezmění, dokud nepoužijete „{ $name }“.
profiles-manage-installations = Spravovat složky hry v Nastavení
profiles-use-installation = Použít tuto složku hry
profiles-d9-title =
    { $count ->
        [one] { $count } mod z „{ $name }“ není ve vaší knihovně
        [few] { $count } mody z „{ $name }“ nejsou ve vaší knihovně
        [many] { $count } modu z „{ $name }“ není ve vaší knihovně
       *[other] { $count } modů z „{ $name }“ není ve vaší knihovně
    }
profiles-d9-file = Soubor
profiles-d9-lead = obsahuje modů: { $listed }. Ve vaší knihovně jich už je { $present }. Těchto { $count } ne:
profiles-d9-list = Chybějící mody
profiles-d9-from-gamebanana = z GameBanany: { $count }
profiles-d9-local-count = místní: { $count }
profiles-gamebanana = GameBanana
profiles-can-download = Lze stáhnout
profiles-local-mod = Místní mod
profiles-cant-download = Nelze stáhnout
profiles-local-why = Byl přidán z jiného počítače, takže není na GameBanana. Požádejte o soubor toho, kdo profil sdílel.
profiles-d9-local-mode = Katalog je vypnutý (místní režim), takže deadloader nemůže stahovat mody. Importujte bez nich a přidejte je ze svého počítače, nebo zapněte katalog v Nastavení.
profiles-d9-after = V obou případech se „{ $name }“ stane vaším vybraným profilem, ale nepoužije se. Složka hry se změní až po stisknutí Použít nebo Hrát.
profiles-import-without = Importovat bez nich
profiles-download-missing = Stáhnout chybějící ({ $count })
profiles-turned-off =
    { $count ->
        [one] { $count } mod vypnut
        [few] { $count } mody vypnuty
        [many] { $count } modu vypnuto
       *[other] { $count } modů vypnuto
    }
profiles-turned-on =
    { $count ->
        [one] { $count } mod zapnut
        [few] { $count } mody zapnuty
        [many] { $count } modu zapnuto
       *[other] { $count } modů zapnuto
    }
profiles-differ = Změnily se jen soubory, které se liší.
profiles-same = Stejné mody už ve hře byly. Zkontrolovalo se jen pořadí a varianty.
profiles-deleted = Profil „{ $name }“ smazán
profiles-deleted-not-applied = Nebyl použitý, takže se složka hry nezměnila.
profiles-deleted-applied =
    { $count ->
        [one] { $count } mod byl odebrán ze složky hry. Zůstává ve vaší knihovně.
        [few] { $count } mody byly odebrány ze složky hry. Zůstávají ve vaší knihovně.
        [many] { $count } modu bylo odebráno ze složky hry. Zůstávají ve vaší knihovně.
       *[other] { $count } modů bylo odebráno ze složky hry. Zůstávají ve vaší knihovně.
    }
profiles-exported = Profil „{ $name }“ exportován
profiles-imported = Profil „{ $name }“ importován
profiles-imported-text = Je vybraný, ale zatím nepoužitý.
profiles-imported-without =
    { $count ->
        [one] Profil „{ $name }“ importován bez { $count } modu
        [few] Profil „{ $name }“ importován bez { $count } modů
        [many] Profil „{ $name }“ importován bez { $count } modu
       *[other] Profil „{ $name }“ importován bez { $count } modů
    }
profiles-imported-without-text = Je vybraný, ale zatím nepoužitý. Chybějící mody můžete přidat později.
profiles-imported-downloading =
    { $count ->
        [one] Profil „{ $name }“ importován. Stahuje se { $count } mod
        [few] Profil „{ $name }“ importován. Stahují se { $count } mody
        [many] Profil „{ $name }“ importován. Stahuje se { $count } modu
       *[other] Profil „{ $name }“ importován. Stahuje se { $count } modů
    }
profiles-imported-downloading-text = Je vybraný, ale zatím nepoužitý. Použijte ho, až se stahování dokončí.
profiles-open-downloads = Otevřít stahování
profiles-undo = Zpět
profiles-check-update = Zkontrolovat aktualizaci programu deadloader
profiles-choose-another = Vybrat jiný soubor
profiles-switcher = Spravovat profily
profiles-saved-as = Uloženo jako
profiles-show-folder = Zobrazit ve složce
