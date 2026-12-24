# Recipe Listing
recipes-title = Všechny recepty
recipes-directory-title = { $name }
recipes-empty = V této složce nebyly nalezeny žádné recepty.
recipes-count =
    { $count ->
        [one] { $count } recept
        [few] { $count } recepty
       *[other] { $count } receptů
    }

# Recipe Display
recipe-ingredients = Ingredience
recipe-steps = Postup
recipe-notes = Poznámky
recipe-cookware = Nádobí
recipe-optional = (nepovinné)
recipe-note-optional = ({ $note }, nepovinné)
recipe-timers = Časovače
recipe-tags = Štítky
recipe-add-to-shopping = Přidat do nákupního seznamu
recipe-add-all-to-shopping = Přidat vše do nákupního seznamu
recipe-scale-label = Násobek
recipe-servings-label = Porce
recipe-written-for =
    { $count ->
        [one] Psáno pro { $count } porci
        [few] Psáno pro { $count } porce
       *[other] Psáno pro { $count } porcí
    }
recipe-written-for-hint = Množství jsou přepočtená z původního receptu. Časy vaření, velikosti forem a koření může být potřeba upravit. Kliknutím se vrátíte k původním porcím.
recipe-scaled-from-original = ×{ $factor } původního receptu
recipe-scaled-from-original-hint = Množství jsou přepočtená z původního receptu. Časy vaření, velikosti forem a koření může být potřeba upravit. Kliknutím se vrátíte k původnímu receptu.
recipe-print = Vytisknout recept
recipe-added = Přidáno!
recipe-main-section = Hlavní část
recipe-preparation = Příprava

# Recipe Metadata
meta-course = Chod
meta-cuisine = Kuchyně
meta-diet = Dieta
meta-author = Autor
meta-source = Zdroj
meta-prep-time = Čas přípravy
meta-cook-time = Čas vaření
meta-total-time = Celkový čas
meta-servings = Porce
meta-difficulty = Obtížnost
meta-description = Popis

# Recipe Types
recipe-type-menu = Menu
recipe-type-plan = Jídelníček
plan-outside = Mimo tento jídelníček
plan-nothing-planned = Nic nenaplánováno
plan-add-to = Přidat: { $meal }, { $day }
plan-line-actions = Změnit
plan-move-to = Přesunout do…
plan-copy-to = Zkopírovat do…
plan-remove = Odebrat
plan-move-title = Přesunout na jiný den
plan-copy-title = Zkopírovat na jiný den
plan-move = Přesunout
plan-copy = Zkopírovat
plan-target-day = Den
plan-target-meal = Jídlo
plan-changed = Jídelníček se od načtení stránky změnil. Obnovte stránku a zkuste to znovu.
plan-save-failed = Jídelníček se nepovedlo uložit.
plan-saved = Jídelníček uložen
plan-reload = Znovu načíst
plan-pick-label = Dny pro nákupní seznam
plan-pick-all = Vše
plan-pick-week = Příštích 7 dní
plan-pick-none = Žádné
plan-add-days = Přidat dny do nákupního seznamu

# Today's Menu Banner
todays-menu-title = Dnešní menu
todays-menu-from = Z
todays-menu-view = Zobrazit menu

# Sort Controls
sort-by = Řadit podle:
sort-name = Název
sort-modified = Upraveno
sort-created = Vytvořeno
sort-direction-toggle = Přepnout směr řazení
random-recipe = Náhodný recept

# Cooking mode note card
recipe-cooking-note = Poznámka

# Tag pages
tags-title = Štítky
tags-empty = Zatím žádné štítky. Přidejte řádek tags do hlavičky receptu, jako tags: večeře, těstoviny, aby se zde objevil.
tag-empty = Žádný recept tento štítek nemá.
tags-count =
    { $count ->
        [one] { $count } štítek
        [few] { $count } štítky
       *[other] { $count } štítků
    }
tags-popular = Populární
tags-all = Všechny štítky
tags-order = Pořadí
tags-order-name = A–Z
tags-order-count = Nejpoužívanější
tags-filter = Filtrovat štítky
tags-filter-empty = Tomuto filtru neodpovídá žádný štítek.
tag-refine = Zúžit
tag-refine-all = Zobrazit každý štítek

# Not translated yet: these messages are in English until a speaker of the language writes them.
meta-created-by = Created by
meta-created-at = Created on
meta-modified-by = Modified by
meta-modified-at = Modified on
meta-file-title = File
meta-translated-from = Translated from

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingredience
cli-recipe-cookware = Nádobí
cli-recipe-steps = Kroky
cli-recipe-instructions = Postup
cli-recipe-description = Popis
cli-recipe-section = Část { $number }
cli-recipe-optional = nepovinné
cli-recipe-note = Poznámka
cli-recipe-recipe = recept
cli-recipe-author = autor
cli-recipe-source = zdroj
cli-recipe-time = čas
cli-recipe-prep-time = doba přípravy
cli-recipe-cook-time = doba vaření
cli-recipe-total-time = celková doba
cli-recipe-servings = porce

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Back to the recipe
