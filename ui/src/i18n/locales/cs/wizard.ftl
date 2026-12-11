# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Průběh nastavení
wizard-caption-setup = První nastavení
wizard-caption-changed = Aktualizované upozornění
wizard-caption-catalog = Zapnutí katalogu
wizard-caption-review = Upozornění při prvním spuštění
wizard-language = Jazyk
wizard-step-welcome = Vítejte
wizard-step-risks = Rizika
wizard-step-network = Síť
wizard-step-privacy = Soukromí
wizard-step-updates = Aktualizace
wizard-step-setup = Nastavení
wizard-step-of = Krok { $n } z 6
wizard-changed-of =
    { $count ->
        [one] { $count } změněný krok
        [few] { $count } změněné kroky
       *[other] { $count } změněných kroků
    }
wizard-meta-changed = Změněno
wizard-meta-kept = Beze změny
wizard-back = Zpět
wizard-next = Další
wizard-finish = Dokončit nastavení
wizard-continue = Pokračovat
wizard-close = Zavřít
wizard-cancel = Zrušit
wizard-to-catalog = Potom se otevře katalog.
wizard-to-library = Potom se otevře knihovna (místní režim).

# Step 1
wizard-s1-title = Vítejte v programu deadloader
wizard-s1-lead = deadloader instaluje mody do Deadlocku z GameBanana nebo z vašeho počítače a ukazuje vám každou změnu, kterou provede.
wizard-f1a = Přidává soubory modů do složky modů a tři řádky do
wizard-f1b = (souboru hry, který Deadlocku říká, aby načítal mody).
wizard-f2 = Vrácení v Nastavení odstraní ze hry soubory a řádky, které přidal deadloader.
wizard-f3a = Všechna jeho data zůstávají ve složce
wizard-f3b = vedle
wizard-f3c = .
wizard-f4 = deadloader není spojen s Valve ani s GameBanana.
wizard-f5 = Svobodný software pod licencí GPL-3, bez jakékoli záruky.
wizard-licence = Licence (GPL-3)
wizard-source = Zdrojový kód

# Step 2
wizard-s2-title = Mody na vlastní riziko
wizard-r1 = Valve nemá pro Deadlock žádná oficiální pravidla pro mody. Používat mody je vaše rozhodnutí a vaše riziko.
wizard-r2 = Aktualizace hry mohou mody rozbít. deadloader se po aktualizaci znovu nastaví, ale mod nemusí fungovat, dokud ho autor neaktualizuje.
wizard-r3 = Mody vytvářejí jiní lidé pod vlastními licencemi. deadloader nemůže ručit za jejich obsah. U každého souboru ukazuje výsledek antivirové kontroly GameBanana.
wizard-agree = Rozumím, že deadloader mění soubory hry a že mody používám na vlastní riziko.
wizard-agree-note = Tím potvrzujete kroky 1 a 2. Bez toho nelze pokračovat.
wizard-agree-error = Zaškrtněte toto políčko, abyste mohli pokračovat.
wizard-agree-reason = Nejdřív zaškrtněte políčko.

# Step 3
wizard-s3-title = Síť a GameBanana
wizard-s3-lead = Katalog používá neoficiální API GameBanana. Kontaktuje tyto hostitele:
wizard-hosts = Servery
wizard-host-api = katalog a stránky modů
wizard-host-images = náhledy a galerie
wizard-host-files = stahování
wizard-host-cache = stahování (files.gamebanana.com sem přesměrovává)
wizard-host-new = Nový
wizard-s3-images = Obrázky z jiných serverů v popisech modů se načtou až poté, co každý server povolíte. Každý požadavek je vidět v sekci
wizard-s3-images-end = .
wizard-activity = Aktivita
wizard-s3-tos = Používat katalog znamená používat GameBanana: platí jejich podmínky použití a GameBanana vyžaduje, aby uživatelům bylo alespoň 13 let.
wizard-tos = Podmínky použití GameBanana
wizard-choice = Jak chcete začít?
wizard-use-catalog = Používat katalog
wizard-use-catalog-text = Procházet a instalovat mody z GameBanana. deadloader se připojuje k hostitelům výše.
wizard-local = Teď ne (místní režim)
wizard-local-text = deadloader se nepřipojuje k internetu a mody přidáváte ze svého počítače. Katalog můžete zapnout později v Nastavení.
wizard-choice-error = Vyberte jednu ze dvou možností.
wizard-choice-reason = Nejdřív vyberte možnost.
wizard-last-time = Vaše předchozí volba
wizard-changed-title = Co se změnilo ({ $date })
wizard-changed-foot = Ostatní kroky jste potvrdili { $date }. Nezměnily se.

# Step 4
wizard-s4-title = Vaše soukromí
wizard-p1 = Žádný účet a žádná telemetrie. deadloader posílá požadavky z předchozího kroku a k tomu kontrolu aktualizací, pokud ji zapnete v dalším kroku.
wizard-p1-local = Žádný účet a žádná telemetrie. Zvolili jste místní režim, takže se deadloader nepřipojuje k internetu.
wizard-p2a = Protokoly zůstávají v tomto počítači, ve složce
wizard-p2b = — a skrývají vaše uživatelské jméno ve Windows:
wizard-p3 = Okno používá Microsoft WebView2, které je součástí Windows a aktualizuje ho Windows. deadloader vypíná online funkce WebView2.
wizard-p4 = Co deadloader udělal, můžete kdykoli zjistit v sekci
wizard-p4-end = .

# Step 5
wizard-s5-title = Aktualizace programu deadloader
wizard-u1 = deadloader může při spuštění zkontrolovat na GitHubu, zda existuje novější verze.
wizard-updates-label = Při spuštění hledat na GitHubu nové verze programu deadloader
wizard-updates-on = Zapnuto
wizard-updates-off = Vypnuto (výchozí)
wizard-updates-na = V místním režimu nedostupné
wizard-u2a = Když je zapnuto, deadloader při každém spuštění pošle jeden požadavek na
wizard-u2b = a řekne vám, zda existuje nová verze.
wizard-u3 = Aktualizujete ručně: novou verzi si stáhnete z GitHubu sami. deadloader nenahrazuje vlastní soubory.
wizard-u4 = V místním režimu nedostupné, protože se deadloader nepřipojuje k internetu. Chcete-li to použít, zapněte katalog v Nastavení.
wizard-u5 = Později to můžete změnit v Nastavení → Obecné.

# Step 6
wizard-s6-title = Nastavení
wizard-s6-lead = deadloader hledal Deadlock a ověřil pár věcí. Zatím se nic nezměnilo. Vše můžete později upravit v Nastavení.
wizard-checking = Kontrola…
wizard-topic-game = Hra
wizard-topic-exe = Umístění programu deadloader
wizard-topic-disk = Místo na disku
wizard-topic-foreign = Složka modů
wizard-topic-gameinfo = Soubor hry pro mody
wizard-game-found = Deadlock nalezen
wizard-game-chosen = Složka vybrána
wizard-change = Změnit…
wizard-game-missing = Deadlock nebyl nalezen
wizard-game-missing-text = Steam nebo Deadlock není nainstalovaný, nebo byla složka hry přesunuta. Vyberte složku hry teď nebo později v Nastavení → Hra.
wizard-browse = Procházet…
wizard-browse-title = Vyberte složku hry
wizard-help = Nápověda
wizard-help-a = Ve Steamu: klikněte pravým tlačítkem na Deadlock → Spravovat → Procházet místní soubory. Vyberte tuto složku. Obvykle končí na
wizard-help-b = .
wizard-exe-ok = Ve stálé složce
wizard-exe-downloads = deadloader je ve složce Stažené soubory
wizard-exe-desktop = deadloader je na ploše
wizard-exe-warn-a = Jeho data leží vedle exe, takže úklid by smazal vaši knihovnu a profily. Zavřete deadloader, přesuňte celou složku na stálé místo, například
wizard-exe-warn-b = , a spusťte ho odtud.
wizard-open-folder = Otevřít složku
wizard-opened = Otevřeno v Průzkumníkovi
wizard-linked = Mody se propojují a nezabírají další místo na disku
wizard-linked-text = deadloader i Deadlock jsou na stejném disku ({ $drive }).
wizard-copied = Mody se budou kopírovat
wizard-copied-text = deadloader je na { $data } a Deadlock na { $game }. Každý zapnutý mod zabere místo podruhé. Knihovna takové mody označuje „Zkopírován“.
wizard-learn-more = Další informace
wizard-drives-more = Propojení umožní hře použít soubor z knihovny bez druhé kopie. Windows propojuje soubory jen na stejném disku. Pokud bude deadloader také na { $game }, nic se nekopíruje.
wizard-foreign-none = Žádné jiné soubory ve složce modů
wizard-foreign-none-text = Ve složce modů nejsou žádné soubory z jiných programů.
wizard-foreign-some =
    { $count ->
        [one] { $count } jiný soubor ve složce modů
        [few] { $count } jiné soubory ve složce modů
       *[other] { $count } jiných souborů ve složce modů
    }
wizard-foreign-some-text = Nejspíš je přidal jiný správce modů nebo ruční instalace. deadloader je nechá, jak jsou. Později si je můžete prohlédnout v Knihovně.
wizard-show-files = Zobrazit soubory
wizard-hide-files = Skrýt soubory
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Bude nastaven
wizard-gi-setup-a = deadloader přidá tři řádky do
wizard-gi-setup-b = při prvním použití modů. Teď se nic nemění.
wizard-gi-ours = Už nastaven
wizard-gi-ours-text = Řádky programu deadloader už tam jsou.
wizard-gi-foreign = Změněn jiným programem
wizard-gi-foreign-text = Soubor neodpovídá originálu. Často to dělá Deadlock Mod Manager. deadloader nepřepisuje změny jiných programů a po nastavení vysvětlí, co dělat.
wizard-what-is = Co to je?
wizard-gi-more = je soubor hry, který Deadlocku říká, jaké složky načíst. Obvykle to opraví ověření souborů hry ve Steamu. deadloader pak přidá své řádky.

# E1
wizard-nw-title = deadloader nemůže uložit svá data.
wizard-nw-why-a = Windows nedovolí ukládat soubory do složky s
wizard-nw-why-b = (například v Program Files).
wizard-nw-path = Složka programu deadloader
wizard-nw-do = Co dělat
wizard-nw-s1 = Ukončete deadloader.
wizard-nw-s2a = Přesuňte celou složku na místo, kam můžete ukládat soubory, například
wizard-nw-s2b = . Nepoužívejte Program Files.
wizard-nw-s3a = Spusťte
wizard-nw-s3b = z nového místa.
wizard-nw-why-folder = deadloader má vše vedle exe. Nic se nerozhází po počítači a smazáním složky deadloader úplně odstraníte.
wizard-nw-details = Podrobnosti
wizard-nw-copy = Kopírovat podrobnosti
wizard-nw-copied = Zkopírováno
wizard-nw-no-log = Neuloženo do protokolu, protože tam deadloader nemůže ukládat soubory.
wizard-exit = Ukončit
