# Recipe Listing
recipes-title = Tutte le ricette
recipes-directory-title = { $name }
recipes-empty = Nessuna ricetta trovata in questa cartella.
recipes-count =
    { $count ->
        [one] { $count } ricetta
       *[other] { $count } ricette
    }

# Recipe Display
recipe-ingredients = Ingredienti
recipe-steps = Preparazione
recipe-notes = Note
recipe-cookware = Utensili
recipe-optional = (facoltativo)
recipe-note-optional = ({ $note }, facoltativo)
recipe-timers = Timer
recipe-tags = Tag
recipe-add-to-shopping = Aggiungi alla lista della spesa
recipe-add-all-to-shopping = Aggiungi tutto alla lista della spesa
recipe-scale-label = Scala
recipe-servings-label = porzioni
recipe-written-for =
    { $count ->
        [one] Scritta per { $count } porzione
       *[other] Scritta per { $count } porzioni
    }
recipe-written-for-hint = Le quantità sono ricalcolate dalla ricetta originale. Tempi di cottura, dimensioni delle teglie e condimento potrebbero richiedere modifiche. Seleziona per tornare alle porzioni originali.
recipe-scaled-from-original = ×{ $factor } della ricetta originale
recipe-scaled-from-original-hint = Le quantità sono ricalcolate dalla ricetta originale. Tempi di cottura, dimensioni delle teglie e condimento potrebbero richiedere modifiche. Seleziona per tornare alla ricetta originale.
recipe-print = Stampa ricetta
recipe-added = Aggiunto!
recipe-main-section = Principale
recipe-preparation = preparazione

# Recipe Metadata
meta-course = Portata
meta-cuisine = Cucina
meta-diet = Dieta
meta-author = Autore
meta-source = Fonte
meta-prep-time = Tempo di preparazione
meta-cook-time = Tempo di cottura
meta-total-time = Tempo totale
meta-servings = Porzioni
meta-difficulty = Difficoltà
meta-description = Descrizione

# Recipe Types
recipe-type-menu = Menù
recipe-type-plan = Piano pasti
plan-outside = Fuori da questo piano
plan-nothing-planned = Niente in programma
plan-add-to = Aggiungi a { $meal }, { $day }
plan-line-actions = Modifica
plan-move-to = Sposta in…
plan-copy-to = Copia in…
plan-remove = Rimuovi
plan-move-title = Sposta in un altro giorno
plan-copy-title = Copia in un altro giorno
plan-move = Sposta
plan-copy = Copia
plan-target-day = Giorno
plan-target-meal = Pasto
plan-changed = Il piano è cambiato da quando la pagina è stata caricata. Ricaricala per vederlo, poi riprova.
plan-save-failed = Impossibile salvare il piano.
plan-saved = Piano salvato
plan-reload = Ricarica
plan-pick-label = Giorni per la lista della spesa
plan-pick-all = Tutti
plan-pick-week = Prossimi 7 giorni
plan-pick-none = Nessuno
plan-add-days = Aggiungi i giorni alla lista della spesa

# Today's Menu Banner
todays-menu-title = Il menù di oggi
todays-menu-from = Da
todays-menu-view = Vedi menù

# Sort Controls
sort-by = Ordina per:
sort-name = Nome
sort-modified = Data di modifica
sort-created = Data di creazione
sort-direction-toggle = Inverti l'ordine
random-recipe = Ricetta a caso

# Nutrition panel and file information
meta-created-by = Creato da
meta-created-at = Creato il
meta-modified-by = Modificato da
meta-modified-at = Modificato il
meta-file-title = File
meta-translated-from = Tradotto da

# Cooking mode note card
recipe-cooking-note = Nota

# Tag pages
tags-title = Etichette
tags-empty = Ancora nessuna etichetta. Aggiungi una riga tags all'intestazione di una ricetta, per esempio tags: cena, pasta, per vederla qui.
tag-empty = Nessuna ricetta ha questa etichetta.
tags-count =
    { $count ->
        [one] { $count } etichetta
       *[other] { $count } etichette
    }
tags-popular = Più popolari
tags-all = Tutte le etichette
tags-order = Ordine
tags-order-name = A–Z
tags-order-count = Più usate
tags-filter = Filtra etichette
tags-filter-empty = Nessuna etichetta corrisponde a questo filtro.
tag-refine = Restringi
tag-refine-all = Mostra tutte le etichette

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingredienti
cli-recipe-cookware = Utensili
cli-recipe-steps = Passaggi
cli-recipe-instructions = Preparazione
cli-recipe-description = Descrizione
cli-recipe-section = Sezione { $number }
cli-recipe-optional = facoltativo
cli-recipe-note = Nota
cli-recipe-recipe = ricetta
cli-recipe-author = autore
cli-recipe-source = fonte
cli-recipe-time = tempo
cli-recipe-prep-time = tempo di preparazione
cli-recipe-cook-time = tempo di cottura
cli-recipe-total-time = tempo totale
cli-recipe-servings = porzioni

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Torna alla ricetta
