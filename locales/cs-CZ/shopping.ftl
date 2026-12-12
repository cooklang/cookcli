# Shopping List
shopping-title = Nákupní seznam
shopping-empty = Váš nákupní seznam je prázdný
shopping-no-items = V nákupním seznamu nejsou žádné položky. Přidejte recepty a začněte.
shopping-no-recipes = Nejsou vybrány žádné recepty. Přidejte recepty ze stránky receptu.
shopping-item-count =
    { $count ->
        [one] { $count } položka
        [few] { $count } položky
       *[other] { $count } položek
    }
shopping-from-recipe = Z receptu { $recipeName }
shopping-clear-confirm = Opravdu chcete vymazat všechny položky?
shopping-added = Do nákupního seznamu přidáno: { $itemName }
shopping-removed = Z nákupního seznamu odebráno: { $itemName }
shopping-cleared = Nákupní seznam vymazán
shopping-export = Exportovat
shopping-import = Importovat
shopping-mark-done = Označit jako hotovo
shopping-mark-undone = Označit jako nehotovo
shopping-selected-recipes = Vybrané recepty
shopping-clear-all = Vymazat vše
shopping-in-pantry = Ve vašich zásobách
shopping-pantry-unused = Soubor zásob se nepovedlo přečíst, takže z tohoto seznamu nebylo nic z vašich zásob odebráno.
shopping-pantry-open = Otevřete zásoby a opravte to
shopping-remove = Odebrat
shopping-extra-items = Další položky
shopping-add-placeholder = Přidat položku, např. Mléko 2 l
shopping-add-label = Přidat položku do nákupního seznamu
shopping-paste-title = Vložené položky
shopping-paste-add = Přidat položky
shopping-paste-remove = Tento řádek vynechat
shopping-paste-restore = Tento řádek vrátit
shopping-item-changed = Tato položka se změnila jinde, takže seznam byl znovu načten. Zkuste úpravu znovu.
shopping-add-recipes-first = Nejdřív prosím přidejte nějaké recepty
shopping-failed-to-generate = Nepovedlo se vygenerovat nákupní seznam
shopping-warnings = Některé recepty si zaslouží kontrolu, takže v seznamu může něco chybět:
shopping-warning-not-a-number = { $recipe }: recept { $reference } nešlo přepočítat na { $amount }, což není číslo. Je v seznamu tak, jak je napsán, ne jako jeho ingredience.
shopping-warning-no-servings = { $recipe }: recept { $reference } nešlo přepočítat na { $amount }: nemá celočíselný počet porcí, např. `servings: 4`. Je v seznamu tak, jak je napsán, ne jako jeho ingredience.
shopping-warning-no-yield = { $recipe }: recept { $reference } nešlo přepočítat na { $amount }: neříká, kolik ho vyjde. Přidejte yield, zapsaný jako číslo%jednotka, např. `yield: 500%{ $unit }`. Je v seznamu tak, jak je napsán, ne jako jeho ingredience.
shopping-warning-yield-unit = { $recipe }: recept { $reference } nešlo přepočítat na { $amount }: jeho výnos je v { $unit }, takže o něj žádejte v { $unit }. Je v seznamu tak, jak je napsán, ne jako jeho ingredience.
shopping-warning-non-positive-base = { $recipe }: recept { $reference } nešlo přepočítat na { $amount }: uvádí `{ $declared }`, takže není z čeho přepočítávat. Je v seznamu tak, jak je napsán, ne jako jeho ingredience.
shopping-failed-to-add = Nepovedlo se přidat do nákupního seznamu
shopping-error = Chyba
shopping-print = Tisk
shopping-include-in-list = Zahrnout do nákupního seznamu
shopping-optional = (nepovinné)
shopping-copy = Zkopírovat
shopping-copied = Zkopírováno!
shopping-copy-failed = Kopírování se nepovedlo
shopping-copy-options = Možnosti kopírování
shopping-copy-include-aisles = Zahrnout názvy oddělení
shopping-copy-include-amounts = Zahrnout množství
