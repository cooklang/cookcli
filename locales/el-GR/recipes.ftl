# Recipe Listing
recipes-title = Όλες οι συνταγές
recipes-directory-title = { $name }
recipes-empty = Δεν βρέθηκαν συνταγές σε αυτόν τον φάκελο.
recipes-count =
    { $count ->
        [one] { $count } συνταγή
       *[other] { $count } συνταγές
    }

# Recipe Display
recipe-ingredients = Υλικά
recipe-steps = Εκτέλεση
recipe-notes = Σημειώσεις
recipe-cookware = Σκεύη
recipe-optional = (προαιρετικό)
recipe-note-optional = ({ $note }, προαιρετικό)
recipe-timers = Χρονόμετρα
recipe-tags = Ετικέτες
recipe-add-to-shopping = Προσθήκη στη λίστα αγορών
recipe-add-all-to-shopping = Προσθήκη όλων στη λίστα αγορών
recipe-scale-label = Αναλογία
recipe-servings-label = μερίδες
recipe-written-for =
    { $count ->
        [one] Γραμμένη για { $count } μερίδα
       *[other] Γραμμένη για { $count } μερίδες
    }
recipe-written-for-hint = Οι ποσότητες έχουν προσαρμοστεί από την αρχική συνταγή. Ίσως χρειαστεί να προσαρμόσετε τους χρόνους μαγειρέματος, το μέγεθος του σκεύους και το αλατοπίπερο. Πατήστε για επιστροφή στις αρχικές μερίδες.
recipe-scaled-from-original = ×{ $factor } της αρχικής συνταγής
recipe-scaled-from-original-hint = Οι ποσότητες έχουν προσαρμοστεί από την αρχική συνταγή. Ίσως χρειαστεί να προσαρμόσετε τους χρόνους μαγειρέματος, το μέγεθος του σκεύους και το αλατοπίπερο. Πατήστε για επιστροφή στην αρχική συνταγή.
recipe-print = Εκτύπωση συνταγής
recipe-added = Προστέθηκε!
recipe-main-section = Κύρια
recipe-preparation = προετοιμασία

# Recipe Metadata
meta-course = Πιάτο
meta-cuisine = Κουζίνα
meta-diet = Διατροφή
meta-author = Συγγραφέας
meta-source = Πηγή
meta-prep-time = Χρόνος προετοιμασίας
meta-cook-time = Χρόνος μαγειρέματος
meta-total-time = Συνολικός χρόνος
meta-servings = Μερίδες
meta-difficulty = Δυσκολία
meta-description = Περιγραφή

# Recipe Types
recipe-type-menu = Μενού
recipe-type-plan = Πρόγραμμα γευμάτων
plan-outside = Εκτός αυτού του προγράμματος
plan-nothing-planned = Τίποτα προγραμματισμένο
plan-add-to = Προσθήκη σε { $meal }, { $day }
plan-line-actions = Αλλαγή
plan-move-to = Μετακίνηση σε…
plan-copy-to = Αντιγραφή σε…
plan-remove = Αφαίρεση
plan-move-title = Μετακίνηση σε άλλη μέρα
plan-copy-title = Αντιγραφή σε άλλη μέρα
plan-move = Μετακίνηση
plan-copy = Αντιγραφή
plan-target-day = Μέρα
plan-target-meal = Γεύμα
plan-changed = Το πρόγραμμα άλλαξε από τότε που φορτώθηκε αυτή η σελίδα. Φορτώστε την ξανά για να το δείτε και δοκιμάστε πάλι.
plan-save-failed = Δεν ήταν δυνατή η αποθήκευση του προγράμματος.
plan-saved = Το πρόγραμμα αποθηκεύτηκε
plan-reload = Επαναφόρτωση
plan-pick-label = Μέρες για τη λίστα αγορών
plan-pick-all = Όλες
plan-pick-week = Επόμενες 7 μέρες
plan-pick-none = Καμία
plan-add-days = Προσθήκη ημερών στη λίστα αγορών

# Today's Menu Banner
todays-menu-title = Το σημερινό μενού
todays-menu-from = Από
todays-menu-view = Προβολή μενού

# Sort Controls
sort-by = Ταξινόμηση κατά:
sort-name = Όνομα
sort-modified = Τροποποίηση
sort-created = Δημιουργία
sort-direction-toggle = Εναλλαγή σειράς ταξινόμησης
random-recipe = Τυχαία συνταγή

# Nutrition panel and file information
meta-created-by = Δημιουργήθηκε από
meta-created-at = Δημιουργήθηκε στις
meta-modified-by = Τροποποιήθηκε από
meta-modified-at = Τροποποιήθηκε στις
meta-file-title = Αρχείο
meta-translated-from = Μετάφραση από

# Cooking mode note card
recipe-cooking-note = Σημείωση

# Tag pages
tags-title = Ετικέτες
tags-empty = Δεν υπάρχουν ακόμα ετικέτες. Προσθέστε μια γραμμή tags στο frontmatter μιας συνταγής, π.χ. tags: δείπνο, ζυμαρικά, για να εμφανιστεί εδώ.
tag-empty = Καμία συνταγή δεν έχει αυτή την ετικέτα.
tags-count =
    { $count ->
        [one] { $count } ετικέτα
       *[other] { $count } ετικέτες
    }
tags-popular = Δημοφιλείς
tags-all = Όλες οι ετικέτες
tags-order = Σειρά
tags-order-name = Α–Ω
tags-order-count = Πιο συχνές
tags-filter = Φιλτράρισμα ετικετών
tags-filter-empty = Καμία ετικέτα δεν ταιριάζει με αυτό το φίλτρο.
tag-refine = Περιορισμός
tag-refine-all = Εμφάνιση όλων των ετικετών

## `cook recipe` output (human, Markdown, LaTeX, Typst). Metadata labels are
## written as they read mid-sentence; LaTeX and Typst capitalise them.
cli-recipe-ingredients = Υλικά
cli-recipe-cookware = Σκεύη
cli-recipe-steps = Βήματα
cli-recipe-instructions = Εκτέλεση
cli-recipe-description = Περιγραφή
cli-recipe-section = Ενότητα { $number }
cli-recipe-optional = προαιρετικό
cli-recipe-note = Σημείωση
cli-recipe-recipe = συνταγή
cli-recipe-author = συγγραφέας
cli-recipe-source = πηγή
cli-recipe-time = χρόνος
cli-recipe-prep-time = χρόνος προετοιμασίας
cli-recipe-cook-time = χρόνος μαγειρέματος
cli-recipe-total-time = συνολικός χρόνος
cli-recipe-servings = μερίδες

# The link back from the page of a family of a recipe (`/detail/<family>/<recipe>`).
family-page-back = Πίσω στη συνταγή
