// MIT License
//
// Copyright (c) 2024 cooklang
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

//! Specific renderer for the `allergens:` family. Allergens are safety
//! information, so the chip writes the first two on the chip itself, readable
//! without hovering or tapping; the bubble has the whole list, and so has the
//! printed page.

use super::{summarize, FamilyRenderer};
use crate::web::templates::MetaListItem;

/// Tabler Icons (MIT license, https://tabler.io/icons).
const ICON_ALERT: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3 21.5 20h-19Z"/><path d="M12 10v4.5M12 17.5h.01"/></svg>"##;

/// How many allergens the chip names before it counts the others.
const SHOWN: usize = 2;

pub(super) struct AllergensRenderer;

impl FamilyRenderer for AllergensRenderer {
    fn chip_icon(&self) -> Option<&'static str> {
        Some(ICON_ALERT)
    }

    fn chip_text(&self, items: &[MetaListItem]) -> String {
        summarize(items, SHOWN)
    }

    /// A printed recipe keeps every allergen, not the first two.
    fn print_text(&self, items: &[MetaListItem]) -> Option<String> {
        Some(summarize(items, items.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(names: &[&str]) -> Vec<MetaListItem> {
        names
            .iter()
            .map(|n| MetaListItem {
                url: None,
                icon: None,
                text: (*n).to_string(),
            })
            .collect()
    }

    #[test]
    fn names_the_first_two_and_counts_the_rest() {
        assert_eq!(
            AllergensRenderer.chip_text(&items(&["eggs", "soy", "sesame", "fish"])),
            "eggs, soy +2"
        );
    }

    #[test]
    fn names_all_of_two_or_fewer() {
        assert_eq!(
            AllergensRenderer.chip_text(&items(&["eggs", "soy"])),
            "eggs, soy"
        );
        assert_eq!(AllergensRenderer.chip_text(&items(&["eggs"])), "eggs");
    }
}
