## Notifications

n1 = Deadlock byl aktualizován. Mody jsou zase zapnuté
    .why = Každá aktualizace hry mody vypne. deadloader je zase zapnul.
n2 = { $name }: nainstalováno a zapnuto
n3 =
    { $count ->
        [one] Je k dispozici { $count } aktualizace modu
        [few] Jsou k dispozici { $count } aktualizace modů
        [many] Je k dispozici { $count } aktualizace modů
       *[other] Je k dispozici { $count } aktualizací modů
    }
n4 = Deadlock je spuštěný
    .why = Vaše změny se použijí, jakmile hru zavřete.
    .pending =
        { $count ->
            [one] { $count } změna čeká
            [few] { $count } změny čekají
            [many] { $count } změny čeká
           *[other] { $count } změn čeká
        }
n5 =
    { $reason ->
        [completed] Přerušená změna byla dokončena
       *[undone] Přerušená změna byla vrácena zpět. Složka hry je jako předtím
    }
n6 =
    { $count ->
        [one] { $count } soubor ve složce modů nepřidal deadloader
        [few] { $count } soubory ve složce modů nepřidal deadloader
        [many] { $count } souboru ve složce modů nepřidal deadloader
       *[other] { $count } souborů ve složce modů nepřidal deadloader
    }
n7 =
    { $when ->
        [today] Offline. Zobrazuje se katalog uložený v { $saved }
       *[earlier] Offline. Zobrazuje se katalog uložený { $saved }
    }
    .why = Stahování bude pokračovat, až budete znovu online.
n8 =
    { $count ->
        [one] Profil „{ $name }“ byl použit. Zapnut { $count } mod
        [few] Profil „{ $name }“ byl použit. Zapnuty { $count } mody
        [many] Profil „{ $name }“ byl použit. Zapnuto { $count } modu
       *[other] Profil „{ $name }“ byl použit. Zapnuto { $count } modů
    }
n9 = deadloader { $version } je k dispozici
n10 = Místní režim je zapnutý
    .why = Katalog je vypnutý a deadloader se nepřipojuje k internetu.
n11 = deadloader a Deadlock jsou na různých discích, takže se mody kopírují
    .why = Zabírá to o { $size } víc místa na disku.
n12 =
    { $count ->
        [one] Deadlock byl zavřen. Byla použita { $count } změna
        [few] Deadlock byl zavřen. Byly použity { $count } změny
        [many] Deadlock byl zavřen. Bylo použito { $count } změny
       *[other] Deadlock byl zavřen. Bylo použito { $count } změn
    }

## Errors: what happened, why, what to do

e1 = deadloader nemůže uložit svá data.
    .why =
        { $reason ->
            [access_denied] Windows nedovolí ukládat soubory do složky s deadloader.exe, například v Program Files.
            [in_use] Jiný program, často antivirus, má otevřený jeden ze souborů programu deadloader.
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] Zavřete ostatní programy a zkuste to znovu.
           *[other] Přesuňte složku programu deadloader na místo, kam můžete ukládat soubory, například D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam se neotevřel.
       *[other] Deadlock nebyl nalezen.
    }
    .why =
        { $reason ->
            [steam] Steam možná není na tomto počítači nainstalovaný.
           *[other] Steam nebo Deadlock není nainstalovaný, nebo byla složka hry přesunuta.
        }
    .todo =
        { $reason ->
            [steam] Otevřete Steam sami a pokračujte tam.
           *[other] Vyberte složku hry sami.
        }
e3 = Jiný program změnil soubor hry gameinfo.gi.
    .why = Mody se nenačtou, dokud soubor nebude v původním stavu. Často ho mění Deadlock Mod Manager.
    .todo = Nechte Steam ověřit soubory hry. O zbytek se postará deadloader.
e4 = Katalog nejde zobrazit.
    .why = Knihovna a profily dál fungují.
    .todo = Zkontrolujte, jestli není aktualizace programu deadloader, nebo to zkuste později.
e5 = GameBanana má teď potíže.
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader to zkusí znovu za { $retry_in_s } sekundu.
                    [few] deadloader to zkusí znovu za { $retry_in_s } sekundy.
                    [many] deadloader to zkusí znovu za { $retry_in_s } sekundy.
                   *[other] deadloader to zkusí znovu za { $retry_in_s } sekund.
                }
           *[later] deadloader to za chvíli zkusí znovu.
        }
e6 =
    { $reason ->
        [local_mode] Místní režim je zapnutý, proto se deadloader nepřipojuje k internetu.
        [download] Mod se nestáhl.
       *[other] deadloader se nemohl připojit.
    }
    .todo =
        { $reason ->
            [local_mode] Zapněte katalog v Nastavení, abyste mohli stahovat mody.
           *[other] Zkontrolujte připojení k internetu a zkuste to znovu.
        }
e7 = Stažený soubor je poškozený.
    .todo = Stáhněte ho znovu.
e8 =
    { $reason ->
        [not_a_vpk] Soubor modu je poškozený.
       *[damaged] Archiv nejde rozbalit.
    }
    .why =
        { $reason ->
            [not_an_archive] Soubor není archiv ZIP, 7z ani RAR.
            [encrypted] Je chráněný heslem.
            [unsupported] Archivy tohoto druhu deadloader otevřít neumí.
            [not_a_vpk] deadloader nemůže přečíst { $entry }.
           *[damaged] Vypadá to, že je poškozený.
        }
    .todo =
        { $reason ->
            [encrypted] Rozbalte ho sami a soubor .vpk přidejte přes „Přidat z počítače“.
            [unsupported] Rozbalte ho sami a soubor .vpk přidejte přes „Přidat z počítače“.
           *[damaged] Zkuste jiný soubor tohoto modu nebo dejte vědět jeho autorovi.
        }
e9 =
    { $reason ->
        [ratio] Tento archiv může být nebezpečný.
       *[other] Archiv je příliš velký.
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Po rozbalení by měl { $unpacked }. Limit je { $limit }.
                   *[no] Po rozbalení má víc než { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Obsahuje { $found } soubor modu. Limit je { $limit }.
                    [few] Obsahuje { $found } soubory modů. Limit je { $limit }.
                    [many] Obsahuje { $found } souboru modů. Limit je { $limit }.
                   *[other] Obsahuje { $found } souborů modů. Limit je { $limit }.
                }
            [ratio] { $entry } je zabalený tak, jak často bývají škodlivé archivy.
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] Zkuste jiný soubor tohoto modu.
            [ratio] Instalujte ho, jen pokud důvěřujete jeho původu. Pak zvyšte limit v části Nastavení → Pokročilé.
           *[other] Pokud mu důvěřujete, zvyšte limit v části Nastavení → Stahování.
        }
e10 = V tomto archivu nejsou žádné soubory modů.
    .why =
        { $listing ->
            [files] Neobsahuje žádné soubory .vpk, jen { $contents }.
           *[empty] Archiv je prázdný.
        }
    .todo = Zkuste jiný soubor tohoto modu. deadloader instaluje jen soubory modů .vpk.
e11 = deadloader nemůže rozbalit tento archiv RAR.
    .todo = Nainstalujte 7-Zip (je zdarma) a zkuste to znovu. Stažený soubor zůstane zachován.
e12 = Nedostatek místa na disku.
    .why =
        { $reason ->
            [space] Je potřeba { $needed } a volno je jen { $available }.
           *[full] Disk je plný.
        }
    .todo = Uvolněte místo nebo smažte staré verze modů v Knihovně a pak to zkuste znovu.
e13 = Změny nelze použít, dokud je Deadlock spuštěný.
    .todo = Zavřete Deadlock. deadloader změny použije hned potom.
e14 = Soubor modu v knihovně chybí nebo je poškozený.
    .todo = Smažte mod a nainstalujte ho znovu.
e15 = Odkaz se nepodařilo otevřít.
    .why = Ve Windows není nastavený výchozí prohlížeč.
    .todo = Zkopírujte odkaz a otevřete ho sami.
e16 =
    { $reason ->
        [bad_address] GameBanana uvedl adresu, která nefunguje.
       *[not_listed]
            { $site ->
                [named] deadloader se nepřipojil k neznámému webu { $host }.
               *[unnamed] deadloader se nepřipojil k neznámému webu.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Zkuste to později.
           *[not_listed] Pokud mu důvěřujete, povolte ho v části Nastavení → Pokročilé.
        }
e17 = Profil se nepodařilo importovat.
    .why =
        { $reason ->
            [newer] Byl vytvořen novější verzí programu deadloader.
            [unreadable] Soubor nelze přečíst. Možná byl přesunut, smazán nebo ho má otevřený jiný program.
           *[not_a_profile] Tento soubor není profil programu deadloader.
        }
    .todo =
        { $reason ->
            [newer] Aktualizujte deadloader a potom profil importujte znovu.
            [unreadable] Zkontrolujte, že soubor stále existuje a žádný jiný program ho nemá otevřený, a zkuste to znovu.
           *[not_a_profile] Zkontrolujte, že jste vybrali správný soubor.
        }
e18 = Soubory ve složce hry se nepodařilo změnit.
    .why =
        { $reason ->
            [access_denied] Windows odepřel přístup ke složce hry.
            [in_use] Soubor používá jiný program, například antivirus nebo jiný správce modů.
           *[other] { "" }
        }
    .todo = Zavřete ostatní programy a zkuste to znovu.
e19 = Obrázek se nepodařilo načíst.
    .todo = Zkuste to později.
e20 = Je zapnuto příliš mnoho modů.
    .why =
        { $free ->
            [one] Hra může načíst ještě { $free } soubor modu. Tento profil jich potřebuje { $wanted }.
            [few] Hra může načíst ještě { $free } soubory modů. Tento profil jich potřebuje { $wanted }.
            [many] Hra může načíst ještě { $free } souboru modů. Tento profil jich potřebuje { $wanted }.
           *[other] Hra může načíst ještě { $free } souborů modů. Tento profil jich potřebuje { $wanted }.
        }
    .todo = Vypněte některé mody nebo vyberte méně doplňků.
e21 = Profil s názvem „{ $name }“ už existuje.
    .why = Na velikosti písmen nezáleží, takže „Main“ a „main“ jsou stejný název.
    .todo = Zvolte jiný název.
e22 = Název „{ $name }“ nelze použít pro profil.
    .todo = Zvolte jiný název, bez tečky na konci a bez znaků \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader nemůže přečíst vaše nastavení.
        [manifest] deadloader nemůže přečíst vaši knihovnu.
       *[other] deadloader nemůže přečíst svůj soubor { $file }.
    }
    .why =
        { $reason ->
            [newer] Soubor uložila novější verze programu deadloader.
           *[damaged] Soubor { $file } je poškozený.
        }
    .todo =
        { $reason ->
            [newer] Aktualizujte deadloader.
           *[damaged]
                { $kind ->
                    [settings] Zatím se používá výchozí nastavení. Soubor zůstane beze změny.
                    [manifest] Pokud je ve složce deadloader-data soubor manifest.json.bak, zavřete deadloader, smažte manifest.json a soubor .bak přejmenujte na manifest.json.
                   *[other] Pokud máte zálohu, obnovte soubor z ní.
                }
        }
e24 = Soubor už na GameBanana není.
    .why = Autor ho odstranil nebo nahradil.
    .todo = Otevřete stránku modu a vyberte jiný soubor, nebo zkontrolujte, zda mod nemá aktualizaci.
e25 = Na straně GameBanana se něco pokazilo.
    .todo = Zkuste to později. Pokud se to opakuje, nahlaste to na stránce programu deadloader na GitHubu.
e26 = Kameru tohoto skinu se nepodařilo opravit.
    .todo = Aktualizujte mod, pokud má novější verzi, nebo ho nechte vypnutý. Původní soubor se nezměnil.
e27 = Mod se nestáhl.
    .why = Tento soubor teď na GameBanana není dostupný.
    .todo = Zkuste to později nebo vyberte jiný soubor na stránce modu.
internal = V programu deadloader se něco pokazilo.
    .todo = Zkuste to znovu. Pokud se to bude opakovat, nahlaste to a přiložte záznam protokolu z Podrobností.

## Buttons named in the texts above

action-retry = Zkusit znovu
action-open-release-page = Otevřít stránku vydání

## Shared pieces

log-entry = Záznam protokolu { $id }
list-more =
    { $count ->
        [one] { $count } další
        [few] { $count } další
        [many] { $count } dalšího
       *[other] { $count } dalších
    }

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } bajt
        [few] { $count } bajty
        [many] { $count } bajtu
       *[other] { $count } bajtů
    }
size-kb = { $value } kB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
