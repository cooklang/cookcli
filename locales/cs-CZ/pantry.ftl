# Pantry
pantry-title = Zásoby
pantry-intro = Co máte doma, podle místa uložení. Nákupní seznam vynechá to, co už máte.
pantry-unreadable = Soubor zásob se nepovedlo přečíst
pantry-empty = Vaše zásoby jsou prázdné
pantry-filters = Zobrazit
pantry-filter-all = Vše
pantry-filter-low = Dochází
pantry-filter-out = Došlo
pantry-filter-expiring = Brzy vyprší
pantry-filter-empty = Tomuto filtru neodpovídá žádná položka.
pantry-stock-ok = Dostatek
pantry-expired = Prošlé
pantry-expires-today = Vyprší dnes
pantry-expires-in =
    { $count ->
        [one] Za { $count } den
        [few] Za { $count } dny
       *[other] Za { $count } dní
    }
pantry-section = { $name }
pantry-no-config = Nebyla nalezena žádná konfigurace zásob
pantry-create-config = Vytvořte soubor pantry.conf, abyste sledovali své zásoby
pantry-configure = Nastavit zásoby →
pantry-manage = Spravovat zásoby

# Pantry Item Fields
pantry-item-name = Název položky
pantry-item-quantity = Množství
pantry-item-bought = Koupeno:
pantry-item-bought-date = Datum nákupu
pantry-item-expire = Vyprší:
pantry-item-expire-date = Datum vypršení
pantry-item-low = Dochází při:
pantry-item-low-threshold = Hranice nízkého stavu
pantry-placeholder-quantity = např. 500%g nebo 2%L
pantry-placeholder-low = např. 100%g nebo 2

# Pantry Actions
pantry-add-item = Přidat položku
pantry-add = Přidat
pantry-edit-item = Upravit položku
pantry-remove-item = Odebrat položku
pantry-remove-confirm = Odebrat { $name } ze sekce { $section }?
pantry-confirm-remove-template = Odebrat %s ze sekce %s?
pantry-mark-low = Označit jako docházející
pantry-restock = Doplnit
pantry-save = Uložit
pantry-cancel = Zrušit
pantry-section-label = Sekce
pantry-section-required = Zadejte název sekce
pantry-general-quantity-only = Položky nad první sekcí mohou mít jen množství. Přesuňte položku do sekce, abyste mohli nastavit data nebo hranici nízkého stavu.
pantry-section-freezer = Mrazák
pantry-section-fridge = Lednice
pantry-section-pantry = Spíž
pantry-section-spices = Koření
pantry-section-general = Bez sekce
pantry-tab-items = Položky
pantry-tab-text = Text
pantry-text-intro = Upravte soubor přímo: řádek [sekce], pak jedna položka na řádek, psaná název = "množství" nebo název = {"{"} quantity = "…", bought = "…", expire = "…", low = "…" {"}"}. Řádky začínající # jsou komentáře.
pantry-text-save = Uložit soubor
pantry-text-saved = Uloženo
pantry-text-conflict = Soubor zásob byl změněn jinde, zatímco jste ho upravovali. Váš text zůstává; uložte znovu, pokud chcete tuto změnu přepsat.
pantry-rename-section = Přejmenovat sekci
pantry-section-name = Název sekce
pantry-failed-rename = Sekci se nepovedlo přejmenovat
pantry-failed-save-file = Soubor se nepovedlo uložit
pantry-optional = (nepovinné)
pantry-failed-add = Položku se nepovedlo přidat
pantry-item-name-required = Zadejte název položky
pantry-item-exists = %s už je v sekci %s
pantry-section-name-taken = Už existuje sekce nebo položka s názvem %s
pantry-failed-update = Položku se nepovedlo aktualizovat
pantry-failed-remove = Položku se nepovedlo odebrat
