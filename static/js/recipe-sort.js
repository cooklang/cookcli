// Sorting of a grid of recipe cards (`#recipes-grid`) by name, modified or
// created date, with the `#sort-controls` select and direction button. Shared
// by the recipe listing and the tag pages.
//
// Sorting is client-side because these pages are also rendered by the static
// site builder, where there is no server to answer a ?sort= query.
(function () {
    const grid = document.getElementById('recipes-grid');
    const controls = document.getElementById('sort-controls');
    const fieldSelect = document.getElementById('sort-field');
    const dirBtn = document.getElementById('sort-dir');
    const createdOption = document.getElementById('sort-created-option');

    if (!grid || !controls || !fieldSelect || !dirBtn) return;

    const STORE_KEY = 'recipes-sort';

    let sortField = 'name';
    let sortDir = 'asc';

    const recipeCards = Array.from(grid.querySelectorAll('[data-type="recipe"]'));

    // "Created" is only offered when every recipe has a creation date;
    // otherwise the column is partly empty and the ordering is arbitrary.
    const allHaveCreated = recipeCards.length > 0 &&
        recipeCards.every(el => el.hasAttribute('data-created'));
    if (!allHaveCreated && createdOption) {
        createdOption.remove();
    }

    // Nothing to sort with fewer than two recipes.
    if (recipeCards.length < 2) return;
    controls.classList.remove('hidden');
    controls.classList.add('flex');

    function restore() {
        let saved = null;
        try {
            saved = JSON.parse(sessionStorage.getItem(STORE_KEY) || 'null');
        } catch (e) {
            // Corrupt value: fall through to the defaults.
        }
        if (!saved) return;
        // The saved field may not exist here — "created" is removed on pages
        // where not every recipe has a date. Treat an invalid field as fully
        // corrupt so a stale direction cannot pair with the wrong field.
        const valid = Array.from(fieldSelect.options).some(o => o.value === saved.field);
        if (!valid) return;
        sortField = saved.field;
        fieldSelect.value = saved.field;
        if (saved.dir === 'asc' || saved.dir === 'desc') {
            sortDir = saved.dir;
        }
    }

    function persist() {
        try {
            sessionStorage.setItem(STORE_KEY, JSON.stringify({ field: sortField, dir: sortDir }));
        } catch (e) {
            // Private browsing or a full quota: sorting still works, it just
            // does not survive navigation.
        }
    }

    function getValue(el) {
        if (sortField === 'name') {
            // data-name rather than the heading text, so a markup change
            // cannot silently break sorting.
            return (el.getAttribute('data-name') || '').trim();
        }
        const raw = el.getAttribute(sortField === 'modified' ? 'data-modified' : 'data-created');
        if (raw === null) return null;
        const n = parseInt(raw, 10);
        return Number.isNaN(n) ? null : n;
    }

    // numeric so "Recipe 10" sorts after "Recipe 9"; sensitivity 'base' so
    // case and accents do not split otherwise-equal names.
    const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });

    function compare(a, b) {
        const av = getValue(a);
        const bv = getValue(b);
        // Missing values sort last in both directions.
        if (av === null && bv === null) return 0;
        if (av === null) return 1;
        if (bv === null) return -1;
        const cmp = typeof av === 'string' ? collator.compare(av, bv) : av - bv;
        return sortDir === 'asc' ? cmp : -cmp;
    }

    function applySort() {
        const all = Array.from(grid.children);
        const dirs = all.filter(el => el.dataset.type === 'directory');
        const recipes = all.filter(el => el.dataset.type === 'recipe');
        const others = all.filter(el => !el.dataset.type);

        recipes.sort(compare);
        // Directories stay grouped above recipes, sorted by name among
        // themselves so their order is deterministic. They only follow
        // sortDir when sorting by name; for date fields they stay A→Z since
        // directories have no modified/created date of their own.
        dirs.sort((a, b) => {
            const cmp = collator.compare(a.getAttribute('data-name') || '', b.getAttribute('data-name') || '');
            return sortField === 'name' && sortDir === 'desc' ? -cmp : cmp;
        });

        const frag = document.createDocumentFragment();
        dirs.forEach(el => frag.appendChild(el));
        recipes.forEach(el => frag.appendChild(el));
        others.forEach(el => frag.appendChild(el));
        grid.appendChild(frag);

        dirBtn.textContent = sortDir === 'asc' ? '↑' : '↓';
    }

    fieldSelect.addEventListener('change', function () {
        sortField = this.value;
        // Dates default to newest first; names to A–Z.
        sortDir = sortField === 'name' ? 'asc' : 'desc';
        applySort();
        persist();
    });

    dirBtn.addEventListener('click', function () {
        sortDir = sortDir === 'asc' ? 'desc' : 'asc';
        applySort();
        persist();
    });

    restore();
    // The server already renders name/asc (natural, case-folded), so on the
    // default sort the DOM is left as served: no reorder on load, and names
    // with accents keep the server's order instead of the collator's.
    if (sortField !== 'name' || sortDir !== 'asc') {
        applySort();
    }
})();
