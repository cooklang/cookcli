// Closes an open `<details class="dropdown">` menu on Escape, returning focus
// to its button, and on a click anywhere outside it. Opening is left to the
// browser, so the menu works before this script loads.
(function () {
    function openDropdowns() {
        return Array.from(document.querySelectorAll('details.dropdown[open]'));
    }

    document.addEventListener('click', function (event) {
        for (const details of openDropdowns()) {
            if (!details.contains(event.target)) details.open = false;
        }
    });

    document.addEventListener('keydown', function (event) {
        if (event.key !== 'Escape') return;
        for (const details of openDropdowns()) {
            details.open = false;
            if (details.contains(document.activeElement)) {
                details.querySelector('summary').focus();
            }
        }
    });
})();
