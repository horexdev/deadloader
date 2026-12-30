# The Library (S4): header, states, list, mod details, overlaps (C1), deleting (D6).
library-title = Libreria
library-total = { $count } mod, { $size } su disco
library-loading = Lettura della libreria…
library-filter-all = Tutte
library-filter-updates = Da aggiornare
library-filter-overlaps = Sovrapposte
library-section-on = Attive nel profilo { $name }
library-section-on-hint = Più una mod è in alto, più conta
library-section-off = Disattivate
library-section-off-hint = Per nome
library-join = { $first }, { $next }
library-row-variant = variante { $name }
library-covers = Copre { $name }
library-covers-more = Copre { $name } e altre { $more }
library-covered = Coperta da { $name }
library-covered-more = Coperta da { $name } e altre { $more }
library-note-damaged = File danneggiati
library-note-camera = Nel gioco la telecamera può sbagliare
library-already-top = È già in cima
library-already-bottom = È già l’ultima
library-profile-empty-title = Ancora nessuna mod nel profilo { $name }
library-profile-empty-text = Attiva qualcosa dall’elenco qui sotto o trova qualcosa di nuovo nel catalogo.
library-profile-empty-local = Attiva qualcosa dall’elenco qui sotto.
library-not-checked = Aggiornamenti non ancora controllati
library-checked-today = Aggiornamenti controllati oggi alle { $time }
library-checked-on = Aggiornamenti controllati il { $date }
library-add-disk = Aggiungi dal tuo PC
library-add-title = Aggiungi mod dal tuo PC
library-add-filter = File di mod
library-added =
    { $count ->
        [one] { $count } mod aggiunta alla tua libreria
       *[other] { $count } mod aggiunte alla tua libreria
    }
library-check = Controlla aggiornamenti
library-checking = Controllo…
library-update-all = Aggiorna tutto
library-review = Rivedi
library-undo = Annulla
library-cancel = Annulla
library-missing-what = Deadlock non è stato trovato
library-missing-why = Steam o Deadlock potrebbero non essere installati, oppure la cartella del gioco è stata spostata. La libreria funziona comunque. Applica e Gioca tornano disponibili quando la cartella del gioco viene trovata.
library-choose-folder = Scegli la cartella del gioco
library-search-again = Cerca di nuovo
library-gameinfo-reset-title = Deadlock è stato aggiornato. Le mod sono disattivate
library-gameinfo-reset-text = L’aggiornamento ha rimosso le righe delle mod da gameinfo.gi. Deadlock si avvia senza mod finché non premi Correggi ora.
library-gameinfo-fix-now = Correggi ora
library-pending = Modifiche in sospeso
library-applying-what = Applicazione del profilo { $name }…
library-applying-why = Puoi continuare a navigare. Gioca torna disponibile al termine.
library-applying-step = Passaggio { $done } di { $total }
library-applying-linked =
    { $count ->
        [one] { $count } file collegato
       *[other] { $count } file collegati
    }
library-applying-copied =
    { $count ->
        [one] { $count } file copiato
       *[other] { $count } file copiati
    }
library-applying-both =
    { $linked ->
        [one] { $linked } file collegato
       *[other] { $linked } file collegati
    }, { $copied ->
        [one] { $copied } copiato
       *[other] { $copied } copiati
    }
library-applying-left-seconds = Mancano circa { $seconds } s
library-applying-left-minutes = Mancano circa { $minutes } min { $seconds } s
library-show = Mostra
library-search = Trova una mod
library-search-clear = Cancella ricerca
library-reorder-hint = Riordina: trascina la maniglia, oppure selezionala e premi Spazio
library-toggle = { $name } attiva
library-toggle-missing = Deadlock non è stato trovato. Scegli la cartella del gioco per applicare le modifiche
library-grip = Sposta { $name }, posizione { $position } di { $total }
library-more = Altre azioni per { $name }
library-live-picked = { $name } presa, posizione { $position } di { $total }. ↑ ↓ per spostarla, Spazio per rilasciarla, Esc per annullare.
library-live-moved = { $name }, posizione { $position } di { $total }.
library-live-moved-grabbed = { $name }, posizione { $position } di { $total }. Spazio per rilasciarla, Esc per annullare.
library-live-dropped = { $name } rilasciata in posizione { $position } di { $total }.
library-live-back = { $name } è di nuovo in posizione { $position } di { $total }.
library-live-drag = Rilascia per mettere { $name } sopra { $above }, in posizione { $position } di { $total }.
library-unknown-author = Autore sconosciuto
library-gamebanana = GameBanana
library-variants = Varianti
library-active = Attiva
library-from = da { $archive }
library-toast-enabled = { $name } attivata
library-toast-disabled = { $name } disattivata
library-toast-variant = { $name } è passata a { $variant }
library-empty-title = La tua libreria è vuota
library-empty-text = Installa mod dal catalogo oppure aggiungi file .vpk, .zip, .7z o .rar dal tuo PC. Puoi anche trascinare i file su questa finestra.
library-empty-local-text = In modalità locale il catalogo è disattivato. Aggiungi file .vpk, .zip, .7z o .rar dal tuo PC, oppure trascinali su questa finestra.
library-browse = Sfoglia il catalogo
library-no-match-title = Nessun risultato
library-no-match-text = Prova un’altra parola o un altro filtro.

## Mod details
library-open-mod-page = Pagina della mod
library-close-details = Chiudi i dettagli
library-is-on = Attiva
library-place = , numero { $place } nell’ordine
library-is-off = Disattivata
library-files-together = Cambiano cose diverse, quindi funzionano insieme.
library-delete-file = Elimina questo file
library-up-to-date = { $version }, per ora niente di più recente
library-others = Altre mod
library-no-overlaps = Non si sovrappone a nessuna
library-show-overlaps = Mostra sovrapposizioni
library-overlaps = Sovrapposizioni
library-close-overlaps = Chiudi sovrapposizioni
library-no-overlaps-title = Nessuna sovrapposizione
library-move-top = Sposta in cima
library-move-up = Sposta su
library-move-down = Sposta giù
library-version = Versione
library-no-version = Nessuna versione indicata
library-imported = Aggiunta dal tuo PC
library-newer-in-library = Nella libreria c’è una versione più recente.
library-switch-to = Passa a
library-delete-old = Elimina versioni precedenti
library-older =
    { $count ->
        [one] { $count } versione precedente conservata · { $size }
       *[other] { $count } versioni precedenti conservate · { $size }
    }
library-files = File di questa mod
library-linked = Nella cartella del gioco · nessuno spazio extra su disco
library-copied = Copiata · { $size } di spazio in più su disco
library-not-in-game = Non nella cartella del gioco
library-local-mod = Mod locale
library-name = Nome nella libreria
library-rename = Rinomina
library-link-label = Pagina GameBanana
library-link-hint = Incolla l’indirizzo della mod per controllarne gli aggiornamenti.
library-link = Collega
library-link-done = Collegata: { $matched } file su { $total } trovati nella pagina.
library-link-not-a-page = Non è una pagina di mod di GameBanana. Incolla un indirizzo come gamebanana.com/mods/123456.
library-link-removed = Questa mod non è più su GameBanana.
library-link-failed = Impossibile leggere la pagina. Controlla l’indirizzo e riprova.
library-imported-from = Importata da
library-delete-mod = Elimina mod
library-open-folder = Apri cartella

## Overlaps (C1)
library-conflicts-sub = Due mod attive cambiano gli stessi file del gioco. Vince quella più in alto nell’elenco.
library-wins = Vince
library-loses = Perde
library-off = Disattivata
library-in-use = In uso
library-conflict-text = Entrambe cambiano { $count } file. Il gioco usa le versioni di { $winner }. Le copie di { $loser } non vengono usate.
library-conflict-off = Entrambe cambiano { $count } file. { $off } è disattivata, quindi il gioco usa le versioni di { $other }.
library-files-count = { $count } file
library-show-more = Mostra altri { $count }
library-move-above = Sposta { $name } sopra
library-disable = Disattiva { $name }
library-pick-variant = Scegli un’altra variante
library-no-variants = Nessuna delle due mod ha varianti
library-done-wins = Fatto. Ora vince { $name }
library-done-off = Fatto. { $off } è disattivata e vengono usati i file di { $other }
library-identical = I file identici non contano come sovrapposizione e non vengono elencati.

## D6 Delete mod
library-d6-title = Eliminare “{ $name }”?
library-d6-files-title = Eliminare i file di “{ $name }”?
library-d6-what = { $count } file · { $size }.
library-d6-profiles =
    { $count ->
        [one] Usata in { $count } profilo: { $names }. Verrà rimossa da quel profilo e dalla cartella del gioco.
       *[other] Usata in { $count } profili: { $names }. Verrà rimossa da essi e dalla cartella del gioco.
    }
library-d6-no-profiles = Nessun profilo la usa.
library-d6-where = Elimina
library-d6-permanently = Definitivamente
library-d6-recycle-bin = Nel Cestino
library-d6-permanent-hint = I file vengono eliminati per sempre. Non si può annullare.
library-d6-bin-hint = Potrai ripristinarla dal Cestino di Windows.
library-d6-confirm = Elimina mod
library-d6-confirm-files = Elimina file
library-deleted = { $name } eliminata
library-deleted-files = { $count } file di { $name } eliminati

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-camera = Telecamera
library-camera-old-title = Vecchia telecamera
library-camera-old-text = Questa skin è stata creata prima dell’aggiornamento del gioco del 16 ottobre 2026. Con essa la telecamera finisce dentro l’eroe e smette di seguirlo.
library-camera-old-hint = deadloader può creare una copia corretta. Occupa altri { $size } su disco; il file originale viene conservato e puoi tornarci in qualsiasi momento.
library-camera-repair = Ripara telecamera
library-camera-repaired-title = Telecamera riparata
library-camera-repaired-text = deadloader ha creato una copia corretta di questa skin e la usa. Il file originale è conservato come versione precedente.
library-camera-use-original = Usa l’originale
library-toast-camera-repaired = Telecamera di { $name } riparata.
library-toast-camera-waits = Il file riparato entrerà nel gioco quando chiuderai Deadlock.
library-toast-camera-original = { $name } usa di nuovo il file originale.
