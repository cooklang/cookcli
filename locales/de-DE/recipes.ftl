# Recipe Listing
recipes-title = Alle Rezepte
recipes-directory-title = { $name }
recipes-empty = Keine Rezepte in diesem Verzeichnis gefunden.
recipes-count =
    { $count ->
        [one] { $count } Rezept
       *[other] { $count } Rezepte
    }

# Recipe Display
recipe-ingredients = Zutaten
recipe-steps = Anleitung
recipe-notes = Notizen
recipe-cookware = Kochgeschirr
recipe-optional = (optional)
recipe-note-optional = ({ $note }, optional)
recipe-timers = Timer
recipe-tags = Schlagwörter
recipe-add-to-shopping = Zur Einkaufsliste hinzufügen
recipe-add-all-to-shopping = Alles zur Einkaufsliste hinzufügen
recipe-scale-label = Skalierung
recipe-servings-label = Portionen
recipe-written-for =
    { $count ->
        [one] Geschrieben für { $count } Portion
       *[other] Geschrieben für { $count } Portionen
    }
recipe-written-for-hint = Die Mengen sind aus dem Originalrezept umgerechnet. Garzeiten, Formgrößen und Würze müssen eventuell angepasst werden. Auswählen, um zu den ursprünglichen Portionen zurückzukehren.
recipe-scaled-from-original = ×{ $factor } des Originalrezepts
recipe-scaled-from-original-hint = Die Mengen sind aus dem Originalrezept umgerechnet. Garzeiten, Formgrößen und Würze müssen eventuell angepasst werden. Auswählen, um zum Originalrezept zurückzukehren.
recipe-print = Rezept drucken
recipe-added = Hinzugefügt!
recipe-main-section = Hauptteil
recipe-preparation = Vorbereitung

# Recipe Metadata
meta-course = Gang
meta-cuisine = Küche
meta-diet = Ernährung
meta-author = Autor
meta-source = Quelle
meta-prep-time = Vorbereitungszeit
meta-cook-time = Kochzeit
meta-total-time = Gesamtzeit
meta-servings = Portionen
meta-difficulty = Schwierigkeit
meta-description = Beschreibung
meta-created-by = Erstellt von
meta-created-at = Erstellt am
meta-modified-by = Geändert von
meta-modified-at = Geändert am
meta-file-title = Datei
meta-translated-from = Übersetzt aus

# Recipe Types
recipe-type-menu = Menü
recipe-type-plan = Essensplan
plan-outside = Außerhalb dieses Plans
plan-nothing-planned = Nichts geplant
plan-add-to = Zu { $meal }, { $day } hinzufügen
plan-line-actions = Ändern
plan-move-to = Verschieben nach…
plan-copy-to = Kopieren nach…
plan-remove = Entfernen
plan-move-title = Auf einen anderen Tag verschieben
plan-copy-title = Auf einen anderen Tag kopieren
plan-move = Verschieben
plan-copy = Kopieren
plan-target-day = Tag
plan-target-meal = Mahlzeit
plan-changed = Der Plan wurde seit dem Laden der Seite geändert. Laden Sie neu, um ihn zu sehen, und versuchen Sie es erneut.
plan-save-failed = Der Plan konnte nicht gespeichert werden.
plan-saved = Plan gespeichert
plan-reload = Neu laden
plan-pick-label = Tage für die Einkaufsliste
plan-pick-all = Alle
plan-pick-week = Nächste 7 Tage
plan-pick-none = Keine
plan-add-days = Tage zur Einkaufsliste hinzufügen

# Today's Menu Banner
todays-menu-title = Heutiges Menü
todays-menu-from = Aus
todays-menu-view = Menü ansehen

# Sort Controls
sort-by = Sortieren nach:
sort-name = Name
sort-modified = Geändert
sort-created = Erstellt
sort-direction-toggle = Sortierrichtung umkehren
random-recipe = Zufälliges Rezept

# Cooking mode note card
recipe-cooking-note = Hinweis

# Tag pages
tags-title = Schlagwörter
tags-empty = Noch keine Schlagwörter. Füge dem Frontmatter eines Rezepts eine tags-Zeile hinzu, etwa tags: Abendessen, Pasta, damit es hier erscheint.
tag-empty = Kein Rezept hat dieses Schlagwort.
tags-count =
    { $count ->
        [one] { $count } Schlagwort
       *[other] { $count } Schlagwörter
    }
tags-popular = Beliebt
tags-all = Alle Schlagwörter
tags-order = Reihenfolge
tags-order-name = A–Z
tags-order-count = Meistgenutzt
tags-filter = Schlagwörter filtern
tags-filter-empty = Kein Schlagwort passt zu diesem Filter.
tag-refine = Eingrenzen
tag-refine-all = Alle Schlagwörter zeigen

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Zutaten
cli-recipe-cookware = Kochgeschirr
cli-recipe-steps = Schritte
cli-recipe-instructions = Anleitung
cli-recipe-description = Beschreibung
cli-recipe-section = Abschnitt { $number }
cli-recipe-optional = optional
cli-recipe-note = Notiz
cli-recipe-recipe = Rezept
cli-recipe-author = Autor
cli-recipe-source = Quelle
cli-recipe-time = Zeit
cli-recipe-prep-time = Vorbereitungszeit
cli-recipe-cook-time = Kochzeit
cli-recipe-total-time = Gesamtzeit
cli-recipe-servings = Portionen

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Zurück zum Rezept
