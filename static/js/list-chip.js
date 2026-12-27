// The chip of a metadata family (`templates/panels/list_chip.html`) opens a bubble with every entry,
// and the nutrition chip (`templates/panels/chip.html`), a link to its own page, opens one with a few
// figures. Both are handled here.
//
// This script alone decides when the bubble is open (CSS only draws `.is-open`), so the pointer, the
// keyboard and a tap cannot disagree. A bubble is open for as long as at least one of these holds:
//   hover:  a mouse is over the chip or its bubble;
//   focus:  the keyboard is on the chip or on a link inside the bubble;
//   pinned: a click or a tap opened it, until the next click, a click elsewhere, or Escape.
// Only one bubble is open at a time, `aria-expanded` follows the state (a list chip is a button; the
// nutrition chip is a link, which a click follows, so it has no pinned state), and the bubble is moved
// sideways when it would leave the screen.
(function () {
    'use strict';

    var CLOSE_DELAY = 150;
    var MARGIN = 8;

    var WRAPS = '.list-chip-wrap, .family-chip-wrap';

    function wraps() {
        return Array.prototype.slice.call(document.querySelectorAll(WRAPS));
    }
    function buttonOf(wrap) {
        return wrap.querySelector('[data-list-chip], .family-chip');
    }
    function tipOf(wrap) {
        return wrap.querySelector('.list-chip-tip, .family-chip-tip');
    }

    // Keeps the bubble on the screen: the CSS puts it at the start edge of the chip, and this moves it
    // by the amount that is missing, whichever way the page is written.
    function place(wrap) {
        var tip = tipOf(wrap);
        tip.style.setProperty('--tip-shift', '0px');
        var rect = tip.getBoundingClientRect();
        var width = document.documentElement.clientWidth;
        var shift = 0;
        if (rect.right > width - MARGIN) shift = width - MARGIN - rect.right;
        if (rect.left + shift < MARGIN) shift = MARGIN - rect.left;
        tip.style.setProperty('--tip-shift', shift + 'px');
    }

    function sync(wrap) {
        var open = !!(wrap._hover || wrap._focus || wrap._pinned);
        wrap.classList.toggle('is-open', open);
        if (buttonOf(wrap).hasAttribute('data-list-chip')) {
            buttonOf(wrap).setAttribute('aria-expanded', open ? 'true' : 'false');
        }
        if (open) place(wrap);
    }

    function clear(wrap) {
        clearTimeout(wrap._timer);
        wrap._hover = wrap._focus = wrap._pinned = false;
        sync(wrap);
    }

    // Opens `wrap` for a reason, and closes every other bubble.
    function show(wrap, reason) {
        wraps().forEach(function (other) {
            if (other !== wrap) clear(other);
        });
        clearTimeout(wrap._timer);
        wrap['_' + reason] = true;
        sync(wrap);
    }

    function setup(wrap) {
        var button = buttonOf(wrap);

        // `_muted` is set by Escape: the pointer or the focus that is still there does not reopen the
        // bubble until it has left and come back.
        wrap.addEventListener('pointerenter', function (event) {
            if (event.pointerType !== 'mouse' || wrap._muted) return;
            show(wrap, 'hover');
        });
        wrap.addEventListener('pointerleave', function (event) {
            if (event.pointerType !== 'mouse') return;
            wrap._muted = false;
            clearTimeout(wrap._timer);
            // A short delay, so that crossing the gap between the chip and its bubble does not close it.
            wrap._timer = setTimeout(function () {
                wrap._hover = false;
                sync(wrap);
            }, CLOSE_DELAY);
        });

        // Only the keyboard opens it on focus: a click focuses the button too, and the click decides.
        wrap.addEventListener('focusin', function (event) {
            if (wrap._muted || !event.target.matches(':focus-visible')) return;
            show(wrap, 'focus');
        });
        wrap.addEventListener('focusout', function (event) {
            if (event.relatedTarget && wrap.contains(event.relatedTarget)) return;
            wrap._muted = false;
            wrap._focus = false;
            sync(wrap);
        });

        if (!button.hasAttribute('data-list-chip')) return;
        button.addEventListener('click', function () {
            wrap._muted = false;
            if (wrap._pinned) {
                // A second click closes the bubble, even with the pointer or the keyboard still on it.
                wrap._hover = wrap._focus = wrap._pinned = false;
                wrap._muted = true;
                sync(wrap);
            } else {
                show(wrap, 'pinned');
            }
        });
    }

    wraps().forEach(setup);

    document.addEventListener('click', function (event) {
        if (event.target.closest && event.target.closest(WRAPS)) return;
        wraps().forEach(clear);
    });

    document.addEventListener('keydown', function (event) {
        if (event.key !== 'Escape') return;
        wraps().forEach(function (wrap) {
            if (!wrap.classList.contains('is-open')) return;
            var focusInside = wrap.contains(document.activeElement);
            wrap._muted = true;
            clear(wrap);
            // Focus on a link of the bubble would be lost with it: give it back to the chip.
            if (focusInside && document.activeElement !== buttonOf(wrap)) buttonOf(wrap).focus();
        });
    });

    window.addEventListener('resize', function () {
        wraps().forEach(function (wrap) {
            if (wrap.classList.contains('is-open')) place(wrap);
        });
    });
})();
