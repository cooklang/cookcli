# Recipe Listing
recipes-title = Alle Recepten
recipes-directory-title = { $name }
recipes-empty = Geen recepten gevonden in deze map.
recipes-count =
    { $count ->
        [one] { $count } recept
       *[other] { $count } recepten
    }

# Recipe Display
recipe-ingredients = Ingrediënten
recipe-steps = Bereidingswijze
recipe-notes = Notities
recipe-cookware = Keukengerei
recipe-optional = (optioneel)
recipe-note-optional = ({ $note }, optioneel)
recipe-timers = Timers
recipe-tags = Tags
recipe-add-to-shopping = Toevoegen aan boodschappenlijst
recipe-add-all-to-shopping = Alles toevoegen aan boodschappenlijst
recipe-scale-label = Schaal
recipe-servings-label = porties
recipe-written-for =
    { $count ->
        [one] Geschreven voor { $count } portie
       *[other] Geschreven voor { $count } porties
    }
recipe-written-for-hint = De hoeveelheden zijn omgerekend vanuit het originele recept. Bereidingstijden, vormgroottes en kruiden moeten mogelijk worden aangepast. Selecteer om terug te gaan naar de oorspronkelijke porties.
recipe-scaled-from-original = ×{ $factor } van het originele recept
recipe-scaled-from-original-hint = De hoeveelheden zijn omgerekend vanuit het originele recept. Bereidingstijden, vormgroottes en kruiden moeten mogelijk worden aangepast. Selecteer om terug te gaan naar het originele recept.
recipe-print = Recept afdrukken
recipe-added = Toegevoegd!
recipe-main-section = Hoofdgedeelte
recipe-preparation = voorbereiding

# Recipe Metadata
meta-course = Gang
meta-cuisine = Keuken
meta-diet = Dieet
meta-author = Auteur
meta-source = Bron
meta-prep-time = Voorbereidingstijd
meta-cook-time = Bereidingstijd
meta-total-time = Totale tijd
meta-servings = Porties
meta-difficulty = Moeilijkheidsgraad
meta-description = Beschrijving
meta-created-by = Aangemaakt door
meta-created-at = Aangemaakt op
meta-modified-by = Gewijzigd door
meta-modified-at = Gewijzigd op
meta-file-title = Bestand
meta-translated-from = Vertaald uit

# Recipe Types
recipe-type-menu = Menu
recipe-type-plan = Maaltijdplan
plan-outside = Buiten dit plan
plan-nothing-planned = Niets gepland
plan-add-to = Toevoegen aan { $meal }, { $day }
plan-line-actions = Wijzigen
plan-move-to = Verplaatsen naar…
plan-copy-to = Kopiëren naar…
plan-remove = Verwijderen
plan-move-title = Naar een andere dag verplaatsen
plan-copy-title = Naar een andere dag kopiëren
plan-move = Verplaatsen
plan-copy = Kopiëren
plan-target-day = Dag
plan-target-meal = Maaltijd
plan-changed = Het plan is gewijzigd sinds deze pagina is geladen. Laad opnieuw om het te zien en probeer het nog eens.
plan-save-failed = Het plan kon niet worden opgeslagen.
plan-saved = Plan opgeslagen
plan-reload = Opnieuw laden
plan-pick-label = Dagen voor de boodschappenlijst
plan-pick-all = Alle
plan-pick-week = Komende 7 dagen
plan-pick-none = Geen
plan-add-days = Dagen aan boodschappenlijst toevoegen

# Today's Menu Banner
todays-menu-title = Menu van Vandaag
todays-menu-from = Van
todays-menu-view = Menu bekijken

# Sort Controls
sort-by = Sorteren op:
sort-name = Naam
sort-modified = Gewijzigd
sort-created = Aangemaakt
sort-direction-toggle = Sorteervolgorde omdraaien
random-recipe = Willekeurig recept

# Cooking mode note card
recipe-cooking-note = Opmerking

# Tag pages
tags-title = Labels
tags-empty = Nog geen labels. Voeg een tags-regel toe aan de frontmatter van een recept, zoals tags: diner, pasta, om het hier te tonen.
tag-empty = Geen enkel recept heeft dit label.
tags-count =
    { $count ->
        [one] { $count } label
       *[other] { $count } labels
    }
tags-popular = Populair
tags-all = Alle labels
tags-order = Volgorde
tags-order-name = A–Z
tags-order-count = Meest gebruikt
tags-filter = Labels filteren
tags-filter-empty = Geen label komt overeen met dit filter.
tag-refine = Verfijnen
tag-refine-all = Alle labels tonen

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingrediënten
cli-recipe-cookware = Keukengerei
cli-recipe-steps = Stappen
cli-recipe-instructions = Bereidingswijze
cli-recipe-description = Beschrijving
cli-recipe-section = Sectie { $number }
cli-recipe-optional = optioneel
cli-recipe-note = Notitie
cli-recipe-recipe = recept
cli-recipe-author = auteur
cli-recipe-source = bron
cli-recipe-time = tijd
cli-recipe-prep-time = voorbereidingstijd
cli-recipe-cook-time = bereidingstijd
cli-recipe-total-time = totale tijd
cli-recipe-servings = porties

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Terug naar het recept
