# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Avanzamento della configurazione
wizard-caption-setup = Prima configurazione
wizard-caption-changed = Avviso aggiornato
wizard-caption-catalog = Attiva il catalogo
wizard-caption-review = Avviso del primo avvio
wizard-language = Lingua
wizard-step-welcome = Benvenuto
wizard-step-risks = Rischi
wizard-step-network = Rete
wizard-step-privacy = Privacy
wizard-step-updates = Aggiornamenti
wizard-step-setup = Configurazione
wizard-step-of = Passo { $n } di 6
wizard-changed-of =
    { $count ->
        [one] { $count } passo modificato
       *[other] { $count } passi modificati
    }
wizard-meta-changed = Modificato
wizard-meta-kept = Invariato
wizard-back = Indietro
wizard-next = Avanti
wizard-finish = Completa la configurazione
wizard-continue = Continua
wizard-close = Chiudi
wizard-cancel = Annulla
wizard-to-catalog = Poi si apre il catalogo.
wizard-to-library = Poi si apre la tua libreria (modalità locale).

# Step 1
wizard-s1-title = Benvenuto in deadloader
wizard-s1-lead = deadloader installa mod per Deadlock da GameBanana o dal tuo PC e ti mostra ogni modifica che fa.
wizard-f1a = Aggiunge file di mod alla cartella delle mod e tre righe a
wizard-f1b = (il file del gioco che dice a Deadlock di caricare le mod).
wizard-f2 = «Ripristina» nelle Impostazioni rimuove dal gioco i file e le righe di deadloader.
wizard-f3a = Tutti i suoi dati restano nella cartella
wizard-f3b = accanto a
wizard-f3c = .
wizard-f4 = deadloader non è affiliato a Valve né a GameBanana.
wizard-f5 = Software libero con licenza GPL-3, fornito senza alcuna garanzia.
wizard-licence = Licenza (GPL-3)
wizard-source = Codice sorgente

# Step 2
wizard-s2-title = Le mod sono a tuo rischio
wizard-r1 = Valve non ha regole ufficiali sulle mod per Deadlock. Usare le mod è una tua decisione e un tuo rischio.
wizard-r2 = Gli aggiornamenti del gioco possono rompere le mod. deadloader si riconfigura dopo un aggiornamento, ma una mod potrebbe non funzionare finché il suo autore non la aggiorna.
wizard-r3 = Le mod sono create da altre persone con le loro licenze. deadloader non può garantirne il contenuto. Per ogni file mostra il risultato dell’antivirus di GameBanana.
wizard-agree = Capisco che deadloader modifica file del gioco e che uso le mod a mio rischio.
wizard-agree-note = Questo conferma i passi 1 e 2. È necessario per continuare.
wizard-agree-error = Spunta questa casella per continuare.
wizard-agree-reason = Prima spunta la casella.

# Step 3
wizard-s3-title = Rete e GameBanana
wizard-s3-lead = Il catalogo usa l’API non ufficiale di GameBanana. Contatta questi host:
wizard-hosts = Host
wizard-host-api = catalogo e pagine delle mod
wizard-host-images = miniature e galleria
wizard-host-files = download
wizard-host-cache = download (files.gamebanana.com reindirizza qui)
wizard-host-new = Nuovo
wizard-s3-images = Le immagini di altri host nelle descrizioni delle mod si caricano solo dopo che hai consentito ciascun host. Ogni richiesta compare in
wizard-s3-images-end = .
wizard-activity = Attività
wizard-s3-tos = Usare il catalogo significa usare GameBanana: valgono i loro termini di servizio, e GameBanana richiede che gli utenti abbiano almeno 13 anni.
wizard-tos = Termini di servizio di GameBanana
wizard-choice = Come vuoi iniziare?
wizard-use-catalog = Usa il catalogo
wizard-use-catalog-text = Sfoglia e installa mod da GameBanana. deadloader si collega agli host qui sopra.
wizard-local = Non ora (modalità locale)
wizard-local-text = deadloader non si collega a Internet e aggiungi le mod dal tuo PC. Puoi attivare il catalogo più tardi nelle Impostazioni.
wizard-choice-error = Scegli una delle due opzioni.
wizard-choice-reason = Prima scegli un’opzione.
wizard-last-time = La tua scelta precedente
wizard-changed-title = Cosa è cambiato ({ $date })
wizard-changed-foot = Hai confermato gli altri passi il { $date }. Non sono cambiati.

# Step 4
wizard-s4-title = La tua privacy
wizard-p1 = Nessun account e nessuna telemetria. deadloader invia le richieste del passo precedente, più il controllo degli aggiornamenti se lo attivi nel prossimo.
wizard-p1-local = Nessun account e nessuna telemetria. Hai scelto la modalità locale, quindi deadloader non si collega a Internet.
wizard-p2a = I log restano su questo PC, nella cartella
wizard-p2b = — e nascondono il tuo nome utente di Windows:
wizard-p3 = La finestra usa Microsoft WebView2, che è incluso in Windows e viene aggiornato da Windows. deadloader disattiva le funzioni online di WebView2.
wizard-p4 = Puoi sempre vedere cosa ha fatto deadloader in
wizard-p4-end = .

# Step 5
wizard-s5-title = Aggiornamenti di deadloader
wizard-u1 = All’avvio deadloader può controllare su GitHub se esiste una versione più recente.
wizard-updates-label = Cerca nuove versioni di deadloader su GitHub all’avvio
wizard-updates-on = Attivo
wizard-updates-off = Disattivo (predefinito)
wizard-updates-na = Non disponibile in modalità locale
wizard-u2a = Se attivo, deadloader fa una richiesta a
wizard-u2b = a ogni avvio e ti dice se esiste una nuova versione.
wizard-u3 = L’aggiornamento è manuale: scarica tu la nuova versione da GitHub. deadloader non sostituisce i propri file.
wizard-u4 = Non disponibile in modalità locale, in cui deadloader non si collega a Internet. Per usarlo, attiva il catalogo nelle Impostazioni.
wizard-u5 = Puoi cambiarlo più tardi in Impostazioni → Generale.

# Step 6
wizard-s6-title = Configurazione
wizard-s6-lead = deadloader ha cercato Deadlock e controllato alcune cose. Non è ancora cambiato nulla. Puoi modificare tutto questo più tardi nelle Impostazioni.
wizard-checking = Controllo in corso…
wizard-topic-game = Gioco
wizard-topic-exe = Posizione di deadloader
wizard-topic-disk = Spazio su disco
wizard-topic-foreign = Cartella delle mod
wizard-topic-gameinfo = File del gioco per le mod
wizard-game-found = Deadlock trovato
wizard-game-chosen = Cartella scelta
wizard-change = Cambia…
wizard-game-missing = Deadlock non trovato
wizard-game-missing-text = Steam o Deadlock non sono installati, oppure la cartella del gioco è stata spostata. Scegli la cartella del gioco ora o più tardi in Impostazioni → Gioco.
wizard-browse = Sfoglia…
wizard-browse-title = Scegli la cartella del gioco
wizard-help = Aiuto
wizard-help-a = In Steam: clic destro su Deadlock → Gestisci → Sfoglia i file locali. Scegli quella cartella. Di solito termina con
wizard-help-b = .
wizard-exe-ok = In una cartella permanente
wizard-exe-downloads = deadloader è nella cartella Download
wizard-exe-desktop = deadloader è sul Desktop
wizard-exe-warn-a = I suoi dati stanno accanto all’exe, quindi una pulizia cancellerebbe la tua libreria e i profili. Chiudi deadloader, sposta l’intera cartella in un posto permanente, ad esempio
wizard-exe-warn-b = , e avvialo da lì.
wizard-open-folder = Apri cartella
wizard-opened = Aperta in Esplora file
wizard-linked = Le mod sono collegate e non occupano spazio extra su disco
wizard-linked-text = deadloader e Deadlock sono sulla stessa unità ({ $drive }).
wizard-copied = Le mod verranno copiate
wizard-copied-text = deadloader è su { $data } e Deadlock su { $game }. Ogni mod attivata occupa il suo spazio una seconda volta. La libreria segna queste mod come «Copiata».
wizard-learn-more = Scopri di più
wizard-drives-more = Un collegamento permette al gioco di usare il file della libreria senza una seconda copia. Windows collega i file solo sulla stessa unità. Se anche deadloader è su { $game }, non viene copiato nulla.
wizard-foreign-none = Nessun altro file nella cartella delle mod
wizard-foreign-none-text = La cartella delle mod non contiene file di altri programmi.
wizard-foreign-some =
    { $count ->
        [one] { $count } altro file nella cartella delle mod
       *[other] { $count } altri file nella cartella delle mod
    }
wizard-foreign-some-text = Probabilmente li ha aggiunti un altro gestore di mod o un’installazione manuale. deadloader li lascia come sono. Puoi esaminarli più tardi nella Libreria.
wizard-show-files = Mostra file
wizard-hide-files = Nascondi file
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Verrà configurato
wizard-gi-setup-a = deadloader aggiunge tre righe a
wizard-gi-setup-b = quando applichi le mod per la prima volta. Ora non viene cambiato nulla.
wizard-gi-ours = Già configurato
wizard-gi-ours-text = Le righe di deadloader ci sono già.
wizard-gi-foreign = Modificato da un altro programma
wizard-gi-foreign-text = Il file non corrisponde all’originale. Spesso è opera di Deadlock Mod Manager. deadloader non sovrascrive le modifiche di un altro programma e dopo la configurazione ti spiega cosa fare.
wizard-what-is = Che cos’è?
wizard-gi-more = è un file del gioco che dice a Deadlock quali cartelle caricare. Di solito si sistema verificando i file del gioco in Steam. Poi deadloader aggiunge le sue righe.

# E1
wizard-nw-title = deadloader non può salvare i suoi dati.
wizard-nw-why-a = Windows non permette di salvare file nella cartella con
wizard-nw-why-b = (ad esempio dentro Program Files).
wizard-nw-path = Cartella di deadloader
wizard-nw-do = Cosa fare
wizard-nw-s1 = Chiudi deadloader.
wizard-nw-s2a = Sposta l’intera cartella in un posto in cui puoi salvare file, ad esempio
wizard-nw-s2b = . Non usare Program Files.
wizard-nw-s3a = Avvia
wizard-nw-s3b = dal nuovo posto.
wizard-nw-why-folder = deadloader tiene tutto accanto all’exe. Nulla viene sparso sul tuo PC, ed eliminare la cartella rimuove deadloader del tutto.
wizard-nw-details = Dettagli
wizard-nw-copy = Copia dettagli
wizard-nw-copied = Copiato
wizard-nw-no-log = Non salvato nel log perché deadloader non può salvare file lì.
wizard-exit = Esci
