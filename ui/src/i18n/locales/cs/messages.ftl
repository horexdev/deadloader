## Notifications

n1 = Deadlock byl aktualizován. Mody jsou zase zapnuté
    .why = Aktualizace odstranila z gameinfo.gi řádky pro mody. deadloader je přidal znovu.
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
           *[other] Windows nemohl uložit soubory do složky s deadloader.exe.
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
            [steam] Steam není nainstalovaný, nebo Windows neví, jak otevírat odkazy Steamu.
           *[other] Steam nebo Deadlock není nainstalovaný, nebo byla složka hry přesunuta.
        }
    .todo =
        { $reason ->
            [steam] Otevřete Steam sami a pokračujte tam.
           *[other] Vyberte složku hry sami.
        }
e3 = Jiný program změnil gameinfo.gi.
    .why = Soubor neodpovídá originálu. Často to dělá Deadlock Mod Manager. deadloader nepřepisuje změny jiných programů.
    .todo = Nechte Steam ověřit soubory hry. deadloader pak přidá své řádky.
e4 = Katalog není k dispozici.
    .why = GameBanana změnil, jak jeho katalog funguje, a tato verze programu deadloader ho nedokáže přečíst. Knihovna a profily dál fungují.
    .todo = Zkontrolujte, zda není k dispozici aktualizace programu deadloader, nebo to zkuste později.
e5 = GameBanana je přetížený.
    .why =
        { $reason ->
            [rate_limited] Příliš mnoho požadavků za krátkou dobu.
            [server] Server GameBanana nahlásil chybu.
            [not_working] GameBanana teď nefunguje správně.
           *[other] Příliš mnoho požadavků nebo chyba serveru.
        }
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
        [gave_up] Mod se nestáhl.
       *[other] Stahování se nezdařilo.
    }
    .why =
        { $reason ->
            [local_mode] Místní režim je zapnutý a deadloader se nepřipojuje k internetu.
            [dns] Adresa serveru pro stahování nebyla nalezena.
            [connect] deadloader se nemohl připojit k serveru pro stahování.
            [tls] Zabezpečené připojení k serveru pro stahování se nepodařilo navázat.
            [timeout] Server příliš dlouho neodpovídal.
            [connection_lost] Připojení bylo přerušeno.
            [http_status] Server odpověděl chybou (HTTP { $status }).
            [gave_up] { "" }
           *[other] Stahování bylo přerušeno.
        }
    .todo =
        { $reason ->
            [local_mode] Zapněte katalog v Nastavení, abyste mohli stahovat mody.
            [gave_up] Zkontrolujte připojení k internetu a zkuste to znovu.
           *[other] Bude pokračovat tam, kde se zastavilo.
        }
e7 = Stažený soubor je poškozený.
    .why =
        { $reason ->
            [size] Jeho velikost neodpovídá té, kterou uvádí GameBanana.
           *[checksum] Jeho kontrolní součet neodpovídá tomu, který uvádí GameBanana.
        }
    .todo = Stáhněte ho znovu.
e8 = Archiv nelze rozbalit.
    .why =
        { $reason ->
            [not_an_archive] Soubor není archiv ZIP, 7z ani RAR. Možná se nestáhl celý.
            [damaged] Archiv je poškozený.
            [encrypted] Archiv je chráněný heslem.
            [unsupported] Používá metodu komprese, kterou deadloader neumí přečíst.
            [not_a_vpk] { $entry } není platný soubor .vpk.
           *[other] Je poškozený nebo má nepodporovaný formát.
        }
    .todo = Zkuste jiný soubor tohoto modu nebo problém nahlaste jeho autorovi.
e9 = Archiv je příliš velký na bezpečné rozbalení.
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
            [ratio] { $entry } je zkomprimovaný víc než { $limit }krát, což je typické pro škodlivý archiv.
            [memory] Rozbalení vyžaduje { $needed } paměti. Limit je { $limit }.
           *[other] Překračuje jeden z bezpečnostních limitů pro archivy.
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
e11 = Na tomto počítači nelze rozbalit archivy RAR.
    .why = Vestavěný nástroj Windows tento RAR nepřečte a 7-Zip ani WinRAR nebyly nalezeny.
    .todo = Nainstalujte 7-Zip (je zdarma) a zkuste to znovu. Stažený soubor zůstane zachován.
e12 = Nedostatek místa na disku.
    .why =
        { $reason ->
            [space] Je potřeba { $needed } a volno je jen { $available }.
           *[full] Disk je plný.
        }
    .todo = Uvolněte místo nebo smažte staré verze modů v Knihovně a pak to zkuste znovu.
e13 = Změny nelze použít, dokud je Deadlock spuštěný.
    .why = Windows zamyká soubory hry, dokud běží.
    .todo = Zavřete Deadlock. deadloader změny použije hned potom.
e14 = Soubor modu v knihovně chybí nebo je poškozený.
    .why = Byl změněn nebo smazán mimo deadloader.
    .todo = Smažte mod a nainstalujte ho znovu.
e15 = Odkaz se nepodařilo otevřít.
    .why = Ve Windows není nastavený výchozí prohlížeč.
    .todo = Zkopírujte odkaz a otevřete ho sami.
e16 = Požadavek byl zablokován.
    .why =
        { $reason ->
            [not_https] Server přesměroval na adresu bez HTTPS. Taková přesměrování deadloader nenásleduje.
            [bad_redirect] Server poslal přesměrování, které deadloader nedokáže následovat.
            [too_many_redirects] Server přesměroval příliš mnohokrát.
           *[not_listed] { $host } není na seznamu povolených hostitelů, takže se k němu deadloader nepřipojil.
        }
    .todo =
        { $reason ->
            [not_listed] Pokud tomuto hostiteli důvěřujete, povolte ho v části Nastavení → Pokročilé. Jinak to můžete ignorovat.
           *[not_https] Zkuste to později.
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
           *[other] Windows nemohl soubory změnit.
        }
    .todo = Zavřete ostatní programy a zkuste to znovu.
e19 = Obrázek se nepodařilo načíst.
    .why =
        { $reason ->
            [no_response] Hostitel neodpověděl.
            [not_an_image] Soubor není obrázek.
            [too_large] Obrázek je příliš velký.
           *[other] Hostitel neposlal použitelný obrázek.
        }
    .todo = Zástupný obrázek zůstane. Můžete to zkusit znovu.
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
    .why = Windows ho nepovoluje jako název souboru. Příklady: CON, tečka na konci nebo kterýkoli ze znaků \ / : * ? " < > |.
    .todo = Zvolte jiný název.
e23 = deadloader nemůže přečíst svůj soubor { $file }.
    .why =
        { $reason ->
            [damaged_at] Soubor je poškozený (řádek { $line }, sloupec { $column }).
            [damaged] Soubor je poškozený.
            [newer] Byl vytvořen novější verzí programu deadloader.
           *[invalid] Jeho obsah neodpovídá tomu, co deadloader očekává.
        }
    .todo =
        { $kind ->
            [settings] Zatím se používá výchozí nastavení. Soubor zůstane beze změny.
            [manifest] Obnovte soubor manifest.json.bak nebo aktualizujte deadloader.
           *[other] Obnovte soubor ze zálohy nebo aktualizujte deadloader.
        }
e24 = Soubor už na GameBanana není.
    .why = Autor ho odstranil nebo nahradil.
    .todo = Otevřete stránku modu a vyberte jiný soubor, nebo zkontrolujte, zda mod nemá aktualizaci.
e25 = GameBanana žádost odmítl.
    .why = Server odpověděl kódem { $status }. Obvykle jde o dočasný problém.
    .todo = Zkuste to později. Pokud se to opakuje, nahlaste to na stránce programu deadloader na GitHubu.
e26 = Kameru tohoto skinu se nepodařilo opravit.
    .why =
        { $reason ->
            [unsupported] Jeho model hrdiny je uložen způsobem, který deadloader neumí přepsat, takže se nic nezměnilo.
            [nothing] deadloader v souboru nenašel žádný model hrdiny se starou kamerou.
            [unreadable] Soubor v knihovně se nepodařilo přečíst.
           *[not_repaired] Opravená kopie měla stále starou kameru, proto ji deadloader zahodil.
        }
    .todo = Aktualizujte mod, pokud má autor novější verzi, nebo ho nechte vypnutý. Původní soubor nebyl změněn.
e27 = Mod se nestáhl.
    .why = Tento soubor teď na GameBanana není dostupný.
    .todo = Zkuste to později nebo vyberte jiný soubor na stránce modu.
internal = V programu deadloader se něco pokazilo.
    .why = Je to chyba v programu deadloader. Nic jste neudělali špatně.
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
