// Filtering a folder's recipe cards (`#recipes-grid`) by the chips in
// `#recipe-filters`: "can make now", and each course, cuisine, diet and tag
// the cards carry. Client-side, like sorting, so the static site does it too;
// the choice stays in the URL (?course=dinner&tag=quick) to share or reload.
//
// Within a group marked `data-any` (course, cuisine: a recipe has one),
// picking two values keeps cards with either. Within the others (diet, tag:
// a recipe can have several), it keeps cards with both. Across groups, a
// card has to pass every one.
(function () {
    const grid = document.getElementById('recipes-grid');
    const panel = document.getElementById('recipe-filters');
    if (!grid || !panel) return;

    const cards = Array.from(grid.querySelectorAll('[data-type="recipe"]'));
    // Nothing to filter with fewer than two recipes.
    if (cards.length < 2) return;

    const groups = Array.from(panel.querySelectorAll('[data-filter-group]'));
    const chips = Array.from(panel.querySelectorAll('.facet-chip[data-filter]'));
    const clear = document.getElementById('filter-clear');
    const anyOf = new Set(
        groups.filter(group => group.hasAttribute('data-any')).map(group => group.dataset.filterGroup)
    );

    // The card attribute each group reads, and whether it holds a list.
    const ATTRIBUTES = {
        cookable: ['cookable', false],
        course: ['course', false],
        cuisine: ['cuisine', false],
        diet: ['diet', true],
        tag: ['tags', true],
    };

    function valuesOf(card, key) {
        const [attribute, list] = ATTRIBUTES[key] || [key, false];
        const raw = card.dataset[attribute];
        if (!raw) return [];
        return list ? raw.split('|').filter(Boolean) : [raw];
    }

    // key -> Set of chosen values, from the URL, keeping only values a chip
    // offers so a stale link cannot empty the page. Values are matched as
    // the slugs are made: ignoring case and surrounding spaces.
    const selected = new Map();
    const params = new URLSearchParams(location.search);
    for (const chip of chips) {
        const key = chip.dataset.filter;
        const wanted = params.getAll(key).map(value => value.trim().toLowerCase());
        if (wanted.includes(chip.dataset.value)) {
            if (!selected.has(key)) selected.set(key, new Set());
            selected.get(key).add(chip.dataset.value);
        }
    }

    // Whether a card passes every group but `skip`.
    function passes(card, skip) {
        for (const [key, chosen] of selected) {
            if (key === skip || chosen.size === 0) continue;
            const values = valuesOf(card, key);
            const ok = anyOf.has(key)
                ? values.some(value => chosen.has(value))
                : Array.from(chosen).every(value => values.includes(value));
            if (!ok) return false;
        }
        return true;
    }

    function apply() {
        for (const card of cards) {
            card.classList.toggle('hidden', !passes(card, null));
        }

        // How many cards each chip would leave: for an either-or group, the
        // cards every other group lets through; otherwise the cards shown.
        for (const chip of chips) {
            const key = chip.dataset.filter;
            const value = chip.dataset.value;
            const on = selected.has(key) && selected.get(key).has(value);
            const skip = anyOf.has(key) ? key : null;
            const n = cards.filter(card => passes(card, skip) && valuesOf(card, key).includes(value)).length;
            chip.setAttribute('aria-pressed', on ? 'true' : 'false');
            chip.querySelector('.facet-count').textContent = n;
            // A value none of the cards left carries would empty the page.
            chip.classList.toggle('hidden', !on && n === 0);
        }
        let anyGroup = false;
        for (const group of groups) {
            const shown = group.querySelector('.facet-chip[data-filter]:not(.hidden)');
            group.classList.toggle('hidden', !shown);
            group.classList.toggle('flex', !!shown);
            if (shown) anyGroup = true;
        }
        // With every group empty — a cookable chip counting zero and nothing
        // else — the panel itself would be a blank strip.
        panel.classList.toggle('hidden', !anyGroup);
        panel.classList.toggle('flex', anyGroup);

        const any = Array.from(selected.values()).some(chosen => chosen.size > 0);
        if (clear) clear.classList.toggle('hidden', !any);
    }

    function remember() {
        const url = new URL(location.href);
        for (const key of Object.keys(ATTRIBUTES)) url.searchParams.delete(key);
        for (const chip of chips) {
            const chosen = selected.get(chip.dataset.filter);
            if (chosen && chosen.has(chip.dataset.value)) {
                url.searchParams.append(chip.dataset.filter, chip.dataset.value);
            }
        }
        history.replaceState(history.state, '', url);
    }

    for (const chip of chips) {
        chip.addEventListener('click', () => {
            const key = chip.dataset.filter;
            if (!selected.has(key)) selected.set(key, new Set());
            const chosen = selected.get(key);
            if (chosen.has(chip.dataset.value)) chosen.delete(chip.dataset.value);
            else chosen.add(chip.dataset.value);
            apply();
            remember();
        });
    }
    if (clear) clear.addEventListener('click', () => {
        selected.clear();
        apply();
        remember();
    });

    apply();
})();
