# Recipe Listing
recipes-title = Alla recept
recipes-directory-title = { $name }
recipes-empty = Inga recept hittades i denna kategori.
recipes-count =
    { $count ->
        [one] { $count } recept
       *[other] { $count } recept
    }

# Recipe Display
recipe-ingredients = Ingredienser
recipe-steps = Instruktioner
recipe-notes = Anteckningar
recipe-cookware = Köksredskap
recipe-optional = (valfritt)
recipe-note-optional = ({ $note }, valfritt)
recipe-timers = Timers
recipe-tags = Taggar
recipe-add-to-shopping = Lägg till handlingslistan
recipe-add-all-to-shopping = Lägg allt till handlingslistan
recipe-scale-label = Skala
recipe-servings-label = portioner
recipe-written-for =
    { $count ->
        [one] Skrivet för { $count } portion
       *[other] Skrivet för { $count } portioner
    }
recipe-written-for-hint = Mängderna är omräknade från originalreceptet. Tillagningstider, formstorlekar och kryddning kan behöva justeras. Välj för att gå tillbaka till de ursprungliga portionerna.
recipe-scaled-from-original = ×{ $factor } av originalreceptet
recipe-scaled-from-original-hint = Mängderna är omräknade från originalreceptet. Tillagningstider, formstorlekar och kryddning kan behöva justeras. Välj för att gå tillbaka till originalreceptet.
recipe-print = Skruv ut recept
recipe-added = Tillagd!
recipe-main-section = Huvud
recipe-preparation = förberedelse

# Recipe Metadata
meta-course = Redskap
meta-cuisine = Kök
meta-diet = Diet
meta-author = Författare
meta-source = Källa
meta-prep-time = Förberedelse tid
meta-cook-time = Tillagnings tid
meta-total-time = Total tid
meta-servings = Portioner
meta-difficulty = Svårighet
meta-description = Beskrivning
meta-created-by = Skapad av
meta-created-at = Skapad
meta-modified-by = Ändrad av
meta-modified-at = Ändrad
meta-file-title = Fil
meta-translated-from = Översatt från

# Recipe Types
recipe-type-menu = Meny
recipe-type-plan = Måltidsplan
plan-outside = Utanför den här planen
plan-nothing-planned = Inget planerat
plan-add-to = Lägg till i { $meal }, { $day }
plan-line-actions = Ändra
plan-move-to = Flytta till…
plan-copy-to = Kopiera till…
plan-remove = Ta bort
plan-move-title = Flytta till en annan dag
plan-copy-title = Kopiera till en annan dag
plan-move = Flytta
plan-copy = Kopiera
plan-target-day = Dag
plan-target-meal = Måltid
plan-changed = Planen har ändrats sedan sidan laddades. Ladda om för att se den och försök igen.
plan-save-failed = Det gick inte att spara planen.
plan-saved = Planen sparad
plan-reload = Ladda om
plan-pick-label = Dagar till inköpslistan
plan-pick-all = Alla
plan-pick-week = Nästa 7 dagar
plan-pick-none = Inga
plan-add-days = Lägg till dagarna i inköpslistan

# Today's Menu Banner
todays-menu-title = Dagens meny
todays-menu-from = Från
todays-menu-view = Visa meny

# Sort Controls
sort-by = Sortera efter:
sort-name = Namn
sort-modified = Ändrad
sort-created = Skapad
sort-direction-toggle = Byt sorteringsriktning
random-recipe = Slumpmässigt recept

# Cooking mode note card
recipe-cooking-note = Anteckning

# Tag pages
tags-title = Taggar
tags-empty = Inga taggar än. Lägg till en tags-rad i ett recepts frontmatter, till exempel tags: middag, pasta, för att visa det här.
tag-empty = Inget recept har den här taggen.
tags-count =
    { $count ->
        [one] { $count } tagg
       *[other] { $count } taggar
    }
tags-popular = Populära
tags-all = Alla taggar
tags-order = Ordning
tags-order-name = A–Ö
tags-order-count = Mest använda
tags-filter = Filtrera taggar
tags-filter-empty = Ingen tagg matchar filtret.
tag-refine = Avgränsa
tag-refine-all = Visa alla taggar

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingredienser
cli-recipe-cookware = Köksredskap
cli-recipe-steps = Steg
cli-recipe-instructions = Instruktioner
cli-recipe-description = Beskrivning
cli-recipe-section = Avsnitt { $number }
cli-recipe-optional = valfritt
cli-recipe-note = Anteckning
cli-recipe-recipe = recept
cli-recipe-author = författare
cli-recipe-source = källa
cli-recipe-time = tid
cli-recipe-prep-time = förberedelsetid
cli-recipe-cook-time = tillagningstid
cli-recipe-total-time = total tid
cli-recipe-servings = portioner

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Tillbaka till receptet
