## Notifications

n1 = Deadlock è stato aggiornato. Le mod sono di nuovo attive
    .why = Ogni aggiornamento del gioco disattiva le mod. deadloader le ha riattivate.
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
           *[other] { "" }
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
            [steam] Forse Steam non è installato su questo PC.
           *[other] Steam o Deadlock non sono installati, oppure la cartella del gioco è stata spostata.
        }
    .todo =
        { $reason ->
            [steam] Apri Steam da te e continua lì.
           *[other] Scegli tu la cartella del gioco.
        }
e3 = Un altro programma ha modificato gameinfo.gi, un file del gioco.
    .why = Le mod non si caricano finché il file non viene ripristinato. Spesso lo modifica Deadlock Mod Manager.
    .todo = Verifica l’integrità dei file di gioco in Steam. Al resto pensa deadloader.
e4 = Non è possibile mostrare il catalogo.
    .why = La libreria e i profili funzionano comunque.
    .todo = Controlla se c’è un aggiornamento di deadloader o riprova più tardi.
e5 = In questo momento GameBanana ha dei problemi.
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
        [local_mode] La modalità locale è attiva, quindi deadloader non va su Internet.
        [download] La mod non è stata scaricata.
       *[other] deadloader non è riuscito a collegarsi.
    }
    .todo =
        { $reason ->
            [local_mode] Attiva il catalogo nelle Impostazioni per scaricare le mod.
           *[other] Controlla la connessione a Internet e riprova.
        }
e7 = Il file scaricato è danneggiato.
    .todo = Scaricalo di nuovo.
e8 =
    { $reason ->
        [not_a_vpk] Il file della mod è danneggiato.
       *[damaged] L’archivio non si può estrarre.
    }
    .why =
        { $reason ->
            [not_an_archive] Il file non è un archivio ZIP, 7z o RAR.
            [encrypted] È protetto da password.
            [unsupported] deadloader non sa aprire archivi di questo tipo.
            [not_a_vpk] deadloader non riesce a leggere { $entry }.
           *[damaged] Sembra danneggiato.
        }
    .todo =
        { $reason ->
            [encrypted] Estrailo tu e aggiungi il file .vpk con “Aggiungi dal tuo PC”.
            [unsupported] Estrailo tu e aggiungi il file .vpk con “Aggiungi dal tuo PC”.
           *[damaged] Prova un altro file di questa mod o avvisa il suo autore.
        }
e9 =
    { $reason ->
        [ratio] Questo archivio potrebbe essere pericoloso.
       *[other] L’archivio è troppo grande.
    }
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
            [ratio] { $entry } è impacchettato come spesso lo sono gli archivi dannosi.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader non riesce a estrarre questo archivio RAR.
    .todo = Installa 7-Zip (è gratuito) e riprova. Il file scaricato viene conservato.
e12 = Spazio su disco insufficiente.
    .why =
        { $reason ->
            [space] Servono { $needed } e ne sono liberi solo { $available }.
           *[full] Il disco è pieno.
        }
    .todo = Libera spazio o elimina le vecchie versioni delle mod nella Libreria, poi riprova.
e13 = Impossibile applicare le modifiche mentre Deadlock è in esecuzione.
    .todo = Chiudi Deadlock. deadloader applica le modifiche subito dopo.
e14 = Un file di mod nella libreria manca o è danneggiato.
    .todo = Elimina la mod e installala di nuovo.
e15 = Impossibile aprire il link.
    .why = In Windows non è impostato un browser predefinito.
    .todo = Copia il link e aprilo tu.
e16 =
    { $reason ->
        [bad_address] GameBanana ha dato un indirizzo che non funziona.
       *[not_listed]
            { $site ->
                [named] deadloader non si è collegato a un sito sconosciuto, { $host }.
               *[unnamed] deadloader non si è collegato a un sito sconosciuto.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Riprova più tardi.
           *[not_listed] Se ti fidi, consentilo in Impostazioni → Avanzate.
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
           *[other] { "" }
        }
    .todo = Chiudi gli altri programmi e riprova.
e19 = Impossibile caricare l’immagine.
    .todo = Riprova più tardi.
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
    .todo = Scegli un altro nome, senza punto alla fine e senza \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader non riesce a leggere le tue impostazioni.
        [manifest] deadloader non riesce a leggere la tua libreria.
       *[other] deadloader non riesce a leggere il suo file { $file }.
    }
    .why =
        { $reason ->
            [newer] Il file è stato salvato da una versione più recente di deadloader.
           *[damaged] Il file { $file } è danneggiato.
        }
    .todo =
        { $reason ->
            [newer] Aggiorna deadloader.
           *[damaged]
                { $kind ->
                    [settings] Per ora vengono usate le impostazioni predefinite. Il file resta così com’è.
                    [manifest] Se nella cartella deadloader-data c’è un file manifest.json.bak, chiudi deadloader, elimina manifest.json e rinomina il file .bak in manifest.json.
                   *[other] Se hai un backup, ripristina il file da lì.
                }
        }
e24 = Il file non è più su GameBanana.
    .why = L’autore l’ha rimosso o sostituito.
    .todo = Apri la pagina della mod per scegliere un altro file, oppure cerca aggiornamenti della mod.
e25 = Qualcosa è andato storto da parte di GameBanana.
    .todo = Riprova più tardi. Se continua a succedere, segnalalo sulla pagina GitHub di deadloader.
e26 = Non è stato possibile riparare la telecamera di questa skin.
    .todo = Aggiorna la mod se c’è una versione più recente, oppure lasciala disattivata. Il file originale non è cambiato.
e27 = La mod non è stata scaricata.
    .why = Questo file non è disponibile su GameBanana in questo momento.
    .todo = Riprova più tardi o scegli un altro file sulla pagina della mod.
internal = Qualcosa è andato storto in deadloader.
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
