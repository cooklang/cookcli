# Recipe Listing
recipes-title = Todas las Recetas
recipes-directory-title = { $name }
recipes-empty = No se encontraron recetas en este directorio.
recipes-count =
    { $count ->
        [one] { $count } receta
       *[other] { $count } recetas
    }

# Recipe Display
recipe-ingredients = Ingredientes
recipe-steps = Instrucciones
recipe-notes = Notas
recipe-cookware = Utensilios
recipe-optional = (opcional)
recipe-note-optional = ({ $note }, opcional)
recipe-timers = Temporizadores
recipe-tags = Etiquetas
recipe-add-to-shopping = Agregar a la lista de compras
recipe-add-all-to-shopping = Agregar todo a la lista de compras
recipe-scale-label = Escala
recipe-servings-label = porciones
recipe-written-for =
    { $count ->
        [one] Escrita para { $count } porción
       *[other] Escrita para { $count } porciones
    }
recipe-written-for-hint = Las cantidades se han recalculado a partir de la receta original. Los tiempos de cocción, el tamaño de los moldes y el condimento pueden necesitar ajustes. Selecciona para volver a las porciones originales.
recipe-scaled-from-original = ×{ $factor } de la receta original
recipe-scaled-from-original-hint = Las cantidades se han recalculado a partir de la receta original. Los tiempos de cocción, el tamaño de los moldes y el condimento pueden necesitar ajustes. Selecciona para volver a la receta original.
recipe-print = Imprimir receta
recipe-added = ¡Agregado!
recipe-main-section = Principal
recipe-preparation = preparación

# Recipe Metadata
meta-course = Plato
meta-cuisine = Cocina
meta-diet = Dieta
meta-author = Autor
meta-source = Fuente
meta-prep-time = Tiempo de Preparación
meta-cook-time = Tiempo de Cocción
meta-total-time = Tiempo Total
meta-servings = Porciones
meta-difficulty = Dificultad
meta-description = Descripción
meta-created-by = Creado por
meta-created-at = Creado el
meta-modified-by = Modificado por
meta-modified-at = Modificado el
meta-file-title = Archivo
meta-translated-from = Traducido de

# Recipe Types
recipe-type-menu = Menú
recipe-type-plan = Plan de comidas
plan-outside = Fuera de este plan
plan-nothing-planned = Nada previsto
plan-add-to = Añadir a { $meal }, { $day }
plan-line-actions = Cambiar
plan-move-to = Mover a…
plan-copy-to = Copiar a…
plan-remove = Quitar
plan-move-title = Mover a otro día
plan-copy-title = Copiar a otro día
plan-move = Mover
plan-copy = Copiar
plan-target-day = Día
plan-target-meal = Comida
plan-changed = El plan ha cambiado desde que se cargó la página. Recárgala para verlo e inténtalo de nuevo.
plan-save-failed = No se pudo guardar el plan.
plan-saved = Plan guardado
plan-reload = Recargar
plan-pick-label = Días para la lista de la compra
plan-pick-all = Todos
plan-pick-week = Próximos 7 días
plan-pick-none = Ninguno
plan-add-days = Añadir días a la lista de la compra

# Today's Menu Banner
todays-menu-title = Menú de Hoy
todays-menu-from = De
todays-menu-view = Ver Menú

# Sort Controls
sort-by = Ordenar por:
sort-name = Nombre
sort-modified = Modificado
sort-created = Creado
sort-direction-toggle = Invertir orden
random-recipe = Receta al azar

# Cooking mode note card
recipe-cooking-note = Nota

# Tag pages
tags-title = Etiquetas
tags-empty = Todavía no hay etiquetas. Añade una línea tags al encabezado de una receta, como tags: cena, pasta, para que aparezca aquí.
tag-empty = Ninguna receta tiene esta etiqueta.
tags-count =
    { $count ->
        [one] { $count } etiqueta
       *[other] { $count } etiquetas
    }
tags-popular = Populares
tags-all = Todas las etiquetas
tags-order = Orden
tags-order-name = A–Z
tags-order-count = Más usadas
tags-filter = Filtrar etiquetas
tags-filter-empty = Ninguna etiqueta coincide con este filtro.
tag-refine = Afinar
tag-refine-all = Mostrar todas las etiquetas

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingredientes
cli-recipe-cookware = Utensilios
cli-recipe-steps = Pasos
cli-recipe-instructions = Instrucciones
cli-recipe-description = Descripción
cli-recipe-section = Sección { $number }
cli-recipe-optional = opcional
cli-recipe-note = Nota
cli-recipe-recipe = receta
cli-recipe-author = autor
cli-recipe-source = fuente
cli-recipe-time = tiempo
cli-recipe-prep-time = tiempo de preparación
cli-recipe-cook-time = tiempo de cocción
cli-recipe-total-time = tiempo total
cli-recipe-servings = porciones

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Volver a la receta
