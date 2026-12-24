// The chip of a metadata family (`templates/panels/list_chip.html`) opens a bubble with every entry.
// A pointer that can hover and the keyboard open it in CSS; this script makes a tap or a click keep it
// open, and a tap elsewhere, Escape or a second tap closes it. One bubble is open at a time.
(function () {
    'use strict';

    function closeAll(except) {
        document.querySelectorAll('.list-chip-wrap.is-open').forEach(function (wrap) {
            if (wrap !== except) {
                wrap.classList.remove('is-open');
                wrap.querySelector('[data-list-chip]').setAttribute('aria-expanded', 'false');
            }
        });
    }

    document.addEventListener('click', function (event) {
        var button = event.target.closest && event.target.closest('[data-list-chip]');
        if (!button) {
            if (!(event.target.closest && event.target.closest('.list-chip-tip'))) closeAll(null);
            return;
        }
        var wrap = button.closest('.list-chip-wrap');
        var open = !wrap.classList.contains('is-open');
        closeAll(wrap);
        wrap.classList.toggle('is-open', open);
        button.setAttribute('aria-expanded', open ? 'true' : 'false');
    });

    document.addEventListener('keydown', function (event) {
        if (event.key !== 'Escape') return;
        var wrap = document.querySelector('.list-chip-wrap.is-open');
        closeAll(null);
        // Hovered or focused, the bubble stays by CSS; blur the chip so Escape closes that too.
        var active = document.activeElement;
        if (active && active.matches && active.matches('[data-list-chip]')) active.blur();
        if (wrap) wrap.querySelector('[data-list-chip]').setAttribute('aria-expanded', 'false');
    });
})();
