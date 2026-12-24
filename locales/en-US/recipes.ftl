# Recipe Listing
recipes-title = All Recipes
recipes-directory-title = { $name }
recipes-empty = No recipes found in this directory.
recipes-count =
    { $count ->
        [one] { $count } recipe
       *[other] { $count } recipes
    }

# Recipe Display
recipe-ingredients = Ingredients
recipe-steps = Instructions
recipe-notes = Notes
recipe-cookware = Cookware
recipe-optional = (optional)
recipe-note-optional = ({ $note }, optional)
recipe-timers = Timers
recipe-tags = Tags
recipe-add-to-shopping = Add to Shopping List
recipe-add-all-to-shopping = Add All to Shopping List
recipe-scale-label = Scale
recipe-servings-label = servings
recipe-written-for =
    { $count ->
        [one] Written for { $count } serving
       *[other] Written for { $count } servings
    }
recipe-written-for-hint = Quantities are scaled from the original recipe. Cooking times, pan sizes and seasoning may need adjusting. Select to go back to the original servings.
recipe-scaled-from-original = ×{ $factor } of the original recipe
recipe-scaled-from-original-hint = Quantities are scaled from the original recipe. Cooking times, pan sizes and seasoning may need adjusting. Select to go back to the original recipe.
recipe-print = Print Recipe
recipe-added = Added!
recipe-main-section = Main
recipe-preparation = preparation

# Recipe Metadata
meta-course = Course
meta-cuisine = Cuisine
meta-diet = Diet
meta-author = Author
meta-source = Source
meta-prep-time = Prep Time
meta-cook-time = Cook Time
meta-total-time = Total Time
meta-servings = Servings
meta-difficulty = Difficulty
meta-description = Description
meta-created-by = Created by
meta-created-at = Created on
meta-modified-by = Modified by
meta-modified-at = Modified on
meta-file-title = File
meta-translated-from = Translated from

# Recipe Types
recipe-type-menu = Menu
recipe-type-plan = Meal Plan
plan-outside = Outside this plan
plan-nothing-planned = Nothing planned
plan-add-to = Add to { $meal }, { $day }
plan-line-actions = Change
plan-move-to = Move to…
plan-copy-to = Copy to…
plan-remove = Remove
plan-move-title = Move to another day
plan-copy-title = Copy to another day
plan-move = Move
plan-copy = Copy
plan-target-day = Day
plan-target-meal = Meal
plan-changed = The plan changed since this page was loaded. Reload to see it, then try again.
plan-save-failed = Could not save the plan.
plan-saved = Plan saved
plan-reload = Reload
plan-pick-label = Days for the shopping list
plan-pick-all = All
plan-pick-week = Next 7 days
plan-pick-none = None
plan-add-days = Add days to shopping list

# Today's Menu Banner
todays-menu-title = Today's Menu
todays-menu-from = From
todays-menu-view = View Menu

# Sort Controls
sort-by = Sort by:
sort-name = Name
sort-modified = Modified
sort-created = Created
sort-direction-toggle = Toggle sort direction
random-recipe = Random recipe

# Cooking mode note card
recipe-cooking-note = Note

# Tag pages
tags-title = Tags
tags-empty = No tags yet. Add a tags line to a recipe's frontmatter, like tags: dinner, pasta, to list it here.
tag-empty = No recipe has this tag.
tags-count =
    { $count ->
        [one] { $count } tag
       *[other] { $count } tags
    }
tags-popular = Popular
tags-all = All tags
tags-order = Order
tags-order-name = A–Z
tags-order-count = Most used
tags-filter = Filter tags
tags-filter-empty = No tag matches this filter.
tag-refine = Narrow down
tag-refine-all = Show every tag

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Ingredients
cli-recipe-cookware = Cookware
cli-recipe-steps = Steps
cli-recipe-instructions = Instructions
cli-recipe-description = Description
cli-recipe-section = Section { $number }
cli-recipe-optional = optional
cli-recipe-note = Note
cli-recipe-recipe = recipe
cli-recipe-author = author
cli-recipe-source = source
cli-recipe-time = time
cli-recipe-prep-time = prep time
cli-recipe-cook-time = cook time
cli-recipe-total-time = total time
cli-recipe-servings = servings

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Back to the recipe
