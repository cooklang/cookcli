# Recipe Listing
recipes-title = Toutes les Recettes
recipes-directory-title = { $name }
recipes-empty = Aucune recette trouvée dans ce répertoire.
recipes-count =
    { $count ->
        [one] { $count } recette
       *[other] { $count } recettes
    }

# Recipe Display
recipe-ingredients = Ingrédients
recipe-steps = Instructions
recipe-notes = Notes
recipe-cookware = Ustensiles
recipe-optional = (optionnel)
recipe-note-optional = ({ $note }, optionnel)
recipe-timers = Minuteries
recipe-tags = Étiquettes
recipe-add-to-shopping = Ajouter à la liste de courses
recipe-add-all-to-shopping = Tout ajouter à la liste de courses
recipe-scale-label = Échelle
recipe-servings-label = portions
recipe-written-for =
    { $count ->
        [one] Prévue pour { $count } portion
       *[other] Prévue pour { $count } portions
    }
recipe-written-for-hint = Les quantités sont recalculées à partir de la recette d'origine. Les temps de cuisson, la taille des moules et l'assaisonnement peuvent demander un ajustement. Sélectionner pour revenir aux portions d'origine.
recipe-scaled-from-original = ×{ $factor } de la recette d'origine
recipe-scaled-from-original-hint = Les quantités sont recalculées à partir de la recette d'origine. Les temps de cuisson, la taille des moules et l'assaisonnement peuvent demander un ajustement. Sélectionner pour revenir à la recette d'origine.
recipe-print = Imprimer la recette
recipe-added = Ajouté !
recipe-main-section = Principal
recipe-preparation = préparation

# Recipe Metadata
meta-course = Plat
meta-cuisine = Cuisine
meta-diet = Régime
meta-author = Auteur
meta-source = Source
meta-prep-time = Temps de Préparation
meta-cook-time = Temps de Cuisson
meta-total-time = Temps Total
meta-servings = Portions
meta-difficulty = Difficulté
meta-description = Description
meta-created-by = Créé par
meta-created-at = Créé le
meta-modified-by = Modifié par
meta-modified-at = Modifié le
meta-file-title = Fichier
meta-translated-from = Traduit de

# Recipe Types
recipe-type-menu = Menu
recipe-type-plan = Planning de repas
plan-outside = Hors de ce planning
plan-nothing-planned = Rien de prévu
plan-add-to = Ajouter à { $meal }, { $day }
plan-line-actions = Modifier
plan-move-to = Déplacer vers…
plan-copy-to = Copier vers…
plan-remove = Retirer
plan-move-title = Déplacer vers un autre jour
plan-copy-title = Copier vers un autre jour
plan-move = Déplacer
plan-copy = Copier
plan-target-day = Jour
plan-target-meal = Repas
plan-changed = Le planning a changé depuis le chargement de la page. Rechargez-la pour le voir, puis réessayez.
plan-save-failed = Impossible d'enregistrer le planning.
plan-saved = Planning enregistré
plan-reload = Recharger
plan-pick-label = Jours pour la liste de courses
plan-pick-all = Tous
plan-pick-week = 7 prochains jours
plan-pick-none = Aucun
plan-add-days = Ajouter les jours à la liste de courses

# Today's Menu Banner
todays-menu-title = Menu du Jour
todays-menu-from = De
todays-menu-view = Voir le Menu

# Sort Controls
sort-by = Trier par :
sort-name = Nom
sort-modified = Modifié
sort-created = Créé
sort-direction-toggle = Inverser l'ordre
random-recipe = Recette au hasard

# Cooking mode note card
recipe-cooking-note = Remarque

# Tag pages
tags-title = Étiquettes
tags-empty = Aucune étiquette pour l'instant. Ajoutez une ligne tags à l'en-tête d'une recette, par exemple tags: dîner, pâtes, pour la retrouver ici.
tag-empty = Aucune recette ne porte cette étiquette.
tags-count =
    { $count ->
        [one] { $count } étiquette
       *[other] { $count } étiquettes
    }
tags-popular = Populaires
tags-all = Toutes les étiquettes
tags-order = Ordre
tags-order-name = A–Z
tags-order-count = Les plus utilisées
tags-filter = Filtrer les étiquettes
tags-filter-empty = Aucune étiquette ne correspond à ce filtre.
tag-refine = Affiner
tag-refine-all = Afficher toutes les étiquettes

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingrédients
cli-recipe-cookware = Ustensiles
cli-recipe-steps = Étapes
cli-recipe-instructions = Instructions
cli-recipe-description = Description
cli-recipe-section = Section { $number }
cli-recipe-optional = optionnel
cli-recipe-note = Note
cli-recipe-recipe = recette
cli-recipe-author = auteur
cli-recipe-source = source
cli-recipe-time = temps
cli-recipe-prep-time = temps de préparation
cli-recipe-cook-time = temps de cuisson
cli-recipe-total-time = temps total
cli-recipe-servings = portions

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Retour à la recette
