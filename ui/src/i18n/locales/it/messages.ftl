## Notifications

n1 = Deadlock è stato aggiornato. Le mod sono di nuovo attive
    .why = L’aggiornamento ha rimosso le righe delle mod da gameinfo.gi. deadloader le ha aggiunte di nuovo.
n2 = { $name } installata e attivata
n3 =
    { $count ->
        [one] { $count } aggiornamento di mod disponibile
       *[other] { $count } aggiornamenti di mod disponibili
    }
n4 = Deadlock è in esecuzione
    .why = Le tue modifiche vengono applicate quando chiudi il gioco.
    .pending =
        { $count ->
            [one] { $count } modifica in sospeso
           *[other] { $count } modifiche in sospeso
        }
n5 =
    { $reason ->
        [completed] Una modifica interrotta è stata completata
       *[undone] Una modifica interrotta è stata annullata. La cartella del gioco è com’era prima
    }
n6 =
    { $count ->
        [one] { $count } file nella cartella delle mod non è stato aggiunto da deadloader
       *[other] { $count } file nella cartella delle mod non sono stati aggiunti da deadloader
    }
n7 =
    { $when ->
        [today] Offline. Viene mostrato il catalogo salvato alle { $saved }
       *[earlier] Offline. Viene mostrato il catalogo salvato il { $saved }
    }
    .why = I download riprendono quando torni online.
n8 =
    { $count ->
        [one] Profilo “{ $name }” applicato. { $count } mod attivata
       *[other] Profilo “{ $name }” applicato. { $count } mod attivate
    }
n9 = deadloader { $version } è disponibile
n10 = La modalità locale è attiva
    .why = Il catalogo è disattivato e deadloader non si collega a Internet.
n11 = deadloader e Deadlock sono su unità diverse, quindi le mod vengono copiate
    .why = Occupano { $size } in più di spazio su disco.
n12 =
    { $count ->
        [one] Deadlock è stato chiuso. { $count } modifica applicata
       *[other] Deadlock è stato chiuso. { $count } modifiche applicate
    }

## Errors: what happened, why, what to do

e1 = deadloader non riesce a salvare i propri dati.
    .why =
        { $reason ->
            [access_denied] Windows non permette di salvare file nella cartella con deadloader.exe, ad esempio dentro “Programmi” (Program Files).
            [in_use] Un altro programma, spesso un antivirus, ha aperto uno dei file di deadloader.
           *[other] Windows non è riuscito a salvare file nella cartella con deadloader.exe.
        }
    .todo =
        { $reason ->
            [in_use] Chiudi gli altri programmi e riprova.
           *[other] Sposta la cartella di deadloader in un posto in cui puoi salvare file, ad esempio D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam non si è aperto.
       *[other] Deadlock non trovato.
    }
    .why =
        { $reason ->
            [steam] Steam non è installato, oppure Windows non sa come aprire i link di Steam.
           *[other] Steam o Deadlock non sono installati, oppure la cartella del gioco è stata spostata.
        }
    .todo =
        { $reason ->
            [steam] Apri Steam da te e continua lì.
           *[other] Scegli tu la cartella del gioco.
        }
e3 = Un altro programma ha modificato gameinfo.gi.
    .why = Il file non corrisponde all’originale. Spesso è opera di Deadlock Mod Manager. deadloader non sovrascrive le modifiche di un altro programma.
    .todo = Verifica l’integrità dei file di gioco in Steam. Poi deadloader aggiunge le sue righe.
e4 = Il catalogo non è disponibile.
    .why = GameBanana ha cambiato il funzionamento del suo catalogo e questa versione di deadloader non riesce a leggerlo. La libreria e i profili funzionano comunque.
    .todo = Controlla se è disponibile un aggiornamento di deadloader o riprova più tardi.
e5 = GameBanana è sovraccarico.
    .why =
        { $reason ->
            [rate_limited] Troppe richieste in poco tempo.
            [server] Il server di GameBanana ha segnalato un errore.
            [not_working] In questo momento GameBanana non funziona bene.
           *[other] Troppe richieste o un errore del server.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader riprova tra { $retry_in_s } secondo.
                   *[other] deadloader riprova tra { $retry_in_s } secondi.
                }
           *[later] deadloader riprova tra poco.
        }
e6 =
    { $reason ->
        [gave_up] Il mod non è stato scaricato.
       *[other] Download non riuscito.
    }
    .why =
        { $reason ->
            [local_mode] La modalità locale è attiva e deadloader non si collega a Internet.
            [dns] L’indirizzo del server di download non è stato trovato.
            [connect] deadloader non è riuscito a connettersi al server di download.
            [tls] Impossibile stabilire una connessione sicura con il server di download.
            [timeout] Il server ha impiegato troppo tempo a rispondere.
            [connection_lost] La connessione si è interrotta.
            [http_status] Il server ha risposto con un errore (HTTP { $status }).
            [gave_up] { "" }
           *[other] Il download è stato interrotto.
        }
    .todo =
        { $reason ->
            [local_mode] Attiva il catalogo nelle Impostazioni per scaricare le mod.
            [gave_up] Controlla la connessione a Internet e riprova.
           *[other] Riprende da dove si era fermato.
        }
e7 = Il file scaricato è danneggiato.
    .why =
        { $reason ->
            [size] La sua dimensione non corrisponde a quella indicata da GameBanana.
           *[checksum] Il suo checksum non corrisponde a quello indicato da GameBanana.
        }
    .todo = Scaricalo di nuovo.
e8 = Impossibile estrarre l’archivio.
    .why =
        { $reason ->
            [not_an_archive] Il file non è un archivio ZIP, 7z o RAR. Forse il download è incompleto.
            [damaged] L’archivio è danneggiato.
            [encrypted] L’archivio è protetto da password.
            [unsupported] Usa un metodo di compressione che deadloader non sa leggere.
            [not_a_vpk] { $entry } non è un file .vpk valido.
           *[other] È danneggiato o usa un formato non supportato.
        }
    .todo = Prova un altro file di questa mod o segnala il problema al suo autore.
e9 = L’archivio è troppo grande per essere estratto in sicurezza.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Una volta estratto occuperebbe { $unpacked }. Il limite è { $limit }.
                   *[no] Una volta estratto supera { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Contiene { $found } file di mod. Il limite è { $limit }.
                   *[other] Contiene { $found } file di mod. Il limite è { $limit }.
                }
            [ratio] { $entry } è compresso più di { $limit } volte, cosa tipica di un archivio dannoso.
            [memory] Per estrarlo servono { $needed } di memoria. Il limite è { $limit }.
           *[other] Supera uno dei limiti di sicurezza per gli archivi.
        }
    .todo =
        { $reason ->
            [memory] Prova un altro file di questa mod.
            [ratio] Installalo solo se ti fidi della sua provenienza. Poi aumenta il limite in Impostazioni → Avanzate.
           *[other] Se ti fidi, aumenta il limite in Impostazioni → Download.
        }
e10 = Nessun file di mod in questo archivio.
    .why =
        { $listing ->
            [files] Non contiene file .vpk, solo { $contents }.
           *[empty] L’archivio è vuoto.
        }
    .todo = Prova un altro file di questa mod. deadloader installa solo file di mod .vpk.
e11 = Impossibile estrarre archivi RAR su questo PC.
    .why = Lo strumento integrato di Windows non riesce a leggere questo RAR, e non sono stati trovati né 7-Zip né WinRAR.
    .todo = Installa 7-Zip (è gratuito) e riprova. Il file scaricato viene conservato.
e12 = Spazio su disco insufficiente.
    .why =
        { $reason ->
            [space] Servono { $needed } e ne sono liberi solo { $available }.
           *[full] Il disco è pieno.
        }
    .todo = Libera spazio o elimina le vecchie versioni delle mod nella Libreria, poi riprova.
e13 = Impossibile applicare le modifiche mentre Deadlock è in esecuzione.
    .why = Windows blocca i file del gioco finché è in esecuzione.
    .todo = Chiudi Deadlock. deadloader applica le modifiche subito dopo.
e14 = Un file di mod nella libreria manca o è danneggiato.
    .why = È stato modificato o eliminato al di fuori di deadloader.
    .todo = Elimina il mod e installalo di nuovo.
e15 = Impossibile aprire il link.
    .why = In Windows non è impostato un browser predefinito.
    .todo = Copia il link e aprilo tu.
e16 = Richiesta bloccata.
    .why =
        { $reason ->
            [not_https] Il server ha reindirizzato a un indirizzo senza HTTPS. deadloader non segue questi reindirizzamenti.
            [bad_redirect] Il server ha inviato un reindirizzamento che deadloader non può seguire.
            [too_many_redirects] Il server ha effettuato troppi reindirizzamenti.
           *[not_listed] { $host } non è nell’elenco degli host consentiti, quindi deadloader non si è connesso.
        }
    .todo =
        { $reason ->
            [not_listed] Se ti fidi di questo host, consentilo in Impostazioni → Avanzate. Altrimenti puoi ignorare questo messaggio.
           *[not_https] Riprova più tardi.
        }
e17 = Impossibile importare il profilo.
    .why =
        { $reason ->
            [newer] È stato creato con una versione più recente di deadloader.
            [unreadable] Il file non è leggibile. Potrebbe essere stato spostato, eliminato o aperto da un altro programma.
           *[not_a_profile] Il file non è un profilo di deadloader.
        }
    .todo =
        { $reason ->
            [newer] Aggiorna deadloader, poi importa di nuovo il profilo.
            [unreadable] Controlla che il file ci sia ancora e che nessun altro programma lo tenga aperto, poi riprova.
           *[not_a_profile] Controlla di aver scelto il file giusto.
        }
e18 = Impossibile modificare i file nella cartella del gioco.
    .why =
        { $reason ->
            [access_denied] Windows ha negato l’accesso alla cartella del gioco.
            [in_use] Un file è in uso da parte di un altro programma, ad esempio un antivirus o un altro gestore di mod.
           *[other] Windows non è riuscito a modificare i file.
        }
    .todo = Chiudi gli altri programmi e riprova.
e19 = Impossibile caricare l’immagine.
    .why =
        { $reason ->
            [no_response] L’host non ha risposto.
            [not_an_image] Il file non è un’immagine.
            [too_large] L’immagine è troppo grande.
           *[other] L’host non ha inviato un’immagine utilizzabile.
        }
    .todo = Il segnaposto rimane. Puoi riprovare.
e20 = Ci sono troppe mod attivate.
    .why =
        { $free ->
            [one] Il gioco può caricare ancora { $free } file di mod. Questo profilo ne richiede { $wanted }.
           *[other] Il gioco può caricare ancora { $free } file di mod. Questo profilo ne richiede { $wanted }.
        }
    .todo = Disattiva alcune mod o scegli meno componenti aggiuntivi.
e21 = Esiste già un profilo chiamato “{ $name }”.
    .why = Maiuscole e minuscole non contano, quindi “Main” e “main” sono lo stesso nome.
    .todo = Scegli un altro nome.
e22 = “{ $name }” non può essere usato come nome di profilo.
    .why = Windows non lo accetta come nome di file. Esempi: CON, un punto finale o uno qualsiasi dei caratteri \ / : * ? " < > |.
    .todo = Scegli un altro nome.
e23 = deadloader non riesce a leggere il proprio file { $file }.
    .why =
        { $reason ->
            [damaged_at] Il file è danneggiato (riga { $line }, colonna { $column }).
            [damaged] Il file è danneggiato.
            [newer] È stato creato con una versione più recente di deadloader.
           *[invalid] Il suo contenuto non è quello che deadloader si aspetta.
        }
    .todo =
        { $kind ->
            [settings] Per ora vengono usate le impostazioni predefinite. Il file resta così com’è.
            [manifest] Ripristina manifest.json.bak o aggiorna deadloader.
           *[other] Ripristina il file da un backup o aggiorna deadloader.
        }
e24 = Il file non è più su GameBanana.
    .why = L’autore l’ha rimosso o sostituito.
    .todo = Apri la pagina del mod per scegliere un altro file, oppure cerca aggiornamenti del mod.
e25 = GameBanana ha rifiutato la richiesta.
    .why = Il server ha risposto con il codice { $status }. Di solito è temporaneo.
    .todo = Riprova più tardi. Se continua a succedere, segnalalo sulla pagina GitHub di deadloader.
e26 = Non è stato possibile riparare la telecamera di questa skin.
    .why =
        { $reason ->
            [unsupported] Il suo modello dell’eroe è salvato in un modo che deadloader non sa riscrivere; non è stato cambiato nulla.
            [nothing] deadloader non ha trovato nel file alcun modello dell’eroe con la vecchia telecamera.
            [unreadable] Non è stato possibile leggere il file nella libreria.
           *[not_repaired] La copia corretta aveva ancora la vecchia telecamera, quindi deadloader l’ha scartata.
        }
    .todo = Aggiorna la mod se l’autore ha una versione più recente, oppure lasciala disattivata. Il file originale non è stato modificato.
e27 = Il mod non è stato scaricato.
    .why = Questo file non è disponibile su GameBanana in questo momento.
    .todo = Riprova più tardi o scegli un altro file sulla pagina del mod.
internal = Si è verificato un problema all’interno di deadloader.
    .why = È un bug di deadloader. Non hai sbagliato niente.
    .todo = Riprova. Se continua a succedere, segnalalo e includi la voce del registro che trovi in Dettagli.

## Buttons named in the texts above

action-retry = Riprova
action-open-release-page = Apri la pagina della versione

## Shared pieces

log-entry = Voce del registro { $id }
list-more = altri { $count }

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } byte
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
