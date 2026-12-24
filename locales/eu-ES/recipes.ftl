# Recipe Listing
recipes-title = Errezeta guztiak
recipes-directory-title = { $name }
recipes-empty = Direktorio honetan ez da errezetarik aurkitu.
recipes-count =
    { $count ->
        [one] { $count } errezeta
       *[other] { $count } errezeta
    }

# Recipe Display
recipe-ingredients = Osagaiak
recipe-steps = Urratsak
recipe-notes = Oharrak
recipe-cookware = Tresnak
recipe-optional = (aukerakoa)
recipe-note-optional = ({ $note }, aukerakoa)
recipe-timers = Tenporizadoreak
recipe-tags = Etiketak
recipe-add-to-shopping = Gehitu erosketa zerrendara
recipe-add-all-to-shopping = Gehitu dena erosketa zerrendara
recipe-scale-label = Eskala
recipe-servings-label = anoa
recipe-written-for = { $count } anorentzat idatzia
recipe-written-for-hint = Kantitateak jatorrizko errezetatik kalkulatu dira. Sukaldatze-denborak, moldeen tamaina eta ongailuak doitu behar izan daitezke. Hautatu jatorrizko anoetara itzultzeko.
recipe-scaled-from-original = Jatorrizko errezetaren ×{ $factor }
recipe-scaled-from-original-hint = Kantitateak jatorrizko errezetatik kalkulatu dira. Sukaldatze-denborak, moldeen tamaina eta ongailuak doitu behar izan daitezke. Hautatu jatorrizko errezetara itzultzeko.
recipe-print = Inprimatu errezeta
recipe-added = Gehituta!
recipe-main-section = Nagusia
recipe-preparation = prestaketa

# Recipe Metadata
meta-course = Platera
meta-cuisine = Sukaldea
meta-diet = Dieta
meta-author = Egilea
meta-source = Iturria
meta-prep-time = Prestaketa denbora
meta-cook-time = Kozinatze denbora
meta-total-time = Denbora guztira
meta-servings = Anoa
meta-difficulty = Zailtasuna
meta-description = Deskribapena
meta-created-by = Sortzailea
meta-created-at = Sortze data
meta-modified-by = Aldatzailea
meta-modified-at = Aldatze data
meta-file-title = Fitxategia
meta-translated-from = Itzulia hemendik:

# Recipe Types
recipe-type-menu = Menua
recipe-type-plan = Otordu-plana
plan-outside = Plan honetatik kanpo
plan-nothing-planned = Ezer ez aurreikusita
plan-add-to = Gehitu hona: { $meal }, { $day }
plan-line-actions = Aldatu
plan-move-to = Eraman hona…
plan-copy-to = Kopiatu hona…
plan-remove = Kendu
plan-move-title = Eraman beste egun batera
plan-copy-title = Kopiatu beste egun batera
plan-move = Eraman
plan-copy = Kopiatu
plan-target-day = Eguna
plan-target-meal = Otordua
plan-changed = Plana aldatu egin da orria kargatu zenetik. Kargatu berriro ikusteko, eta saiatu berriro.
plan-save-failed = Ezin izan da plana gorde.
plan-saved = Plana gordeta
plan-reload = Kargatu berriro
plan-pick-label = Erosketa-zerrendarako egunak
plan-pick-all = Guztiak
plan-pick-week = Hurrengo 7 egunak
plan-pick-none = Bat ere ez
plan-add-days = Gehitu egunak erosketa-zerrendara

# Today's Menu Banner
todays-menu-title = Gaurko menua
todays-menu-from = Nondik
todays-menu-view = Ikusi menua

# Sort Controls
sort-by = Ordenatu:
sort-name = Izena
sort-modified = Aldatua
sort-created = Sortua
sort-direction-toggle = Ordena aldatu
random-recipe = Ausazko errezeta

# Cooking mode note card
recipe-cooking-note = Oharra

# Tag pages
tags-title = Etiketak
tags-empty = Oraindik ez dago etiketarik. Gehitu tags lerro bat errezeta baten goiburuan, adibidez tags: afaria, pasta, hemen ager dadin.
tag-empty = Ez dago etiketa hau duen errezetarik.
tags-count =
    { $count ->
        [one] { $count } etiketa
       *[other] { $count } etiketa
    }
tags-popular = Ezagunenak
tags-all = Etiketa guztiak
tags-order = Ordena
tags-order-name = A–Z
tags-order-count = Erabilienak
tags-filter = Iragazi etiketak
tags-filter-empty = Ez dago iragazki honekin bat datorren etiketarik.
tag-refine = Fintu
tag-refine-all = Erakutsi etiketa guztiak

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Osagaiak
cli-recipe-cookware = Tresnak
cli-recipe-steps = Urratsak
cli-recipe-instructions = Urratsak
cli-recipe-description = Deskribapena
cli-recipe-section = { $number }. atala
cli-recipe-optional = aukerakoa
cli-recipe-note = Oharra
cli-recipe-recipe = errezeta
cli-recipe-author = egilea
cli-recipe-source = iturria
cli-recipe-time = denbora
cli-recipe-prep-time = prestaketa denbora
cli-recipe-cook-time = kozinatze denbora
cli-recipe-total-time = denbora guztira
cli-recipe-servings = anoa

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Itzuli errezetara
