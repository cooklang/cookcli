import { test, expect, Page } from '@playwright/test';
import { TestHelpers } from '../fixtures/test-helpers';

// The seed's top-level recipes: three Italian (Neapolitan Pizza, the
// risotto, the lamb chops) and one Thai (Thai Green Curry), beside two menus
// with no cuisine. The risotto is the vegetarian one, tagged italian and rice.
const RISOTTO = 'Classic Risotto alla Milanese';
const LAMB = 'Sicilian-style Scottadito Lamb Chops';

const shownNames = (page: Page) =>
  page.locator('#recipes-grid [data-type="recipe"]:not(.hidden)').evaluateAll((els) =>
    els.map((el) => el.getAttribute('data-name') ?? '').sort(),
  );

const chip = (page: Page, filter: string, value: string) =>
  page.locator(`#recipe-filters .facet-chip[data-filter="${filter}"][data-value="${value}"]`);

test.describe('Recipes index filters', () => {
  let helpers: TestHelpers;

  test.beforeEach(async ({ page }) => {
    helpers = new TestHelpers(page);
  });

  test('a cuisine keeps only its recipes, in the URL too', async ({ page }) => {
    await helpers.navigateTo('/');
    await expect(page.locator('#recipe-filters')).toBeVisible();
    const all = await shownNames(page);

    await chip(page, 'cuisine', 'thai').click();
    await expect(chip(page, 'cuisine', 'thai')).toHaveAttribute('aria-pressed', 'true');
    expect(await shownNames(page)).toEqual(['Thai Green Curry']);
    expect(new URL(page.url()).searchParams.getAll('cuisine')).toEqual(['thai']);

    await page.locator('#filter-clear').click();
    expect(await shownNames(page)).toEqual(all);
    expect(new URL(page.url()).search).toBe('');
    await expect(page.locator('#filter-clear')).toBeHidden();
  });

  test('two cuisines keep recipes of either', async ({ page }) => {
    await helpers.navigateTo('/?cuisine=thai&cuisine=italian');
    expect(await shownNames(page)).toEqual(
      ['Neapolitan Pizza', RISOTTO, 'Thai Green Curry', LAMB].sort(),
    );
    // Another cuisine would still add recipes, so it keeps its full count.
    await expect(chip(page, 'cuisine', 'italian').locator('.facet-count')).toHaveText('3');
  });

  test('two tags keep recipes with both', async ({ page }) => {
    // The lamb chops are Italian by cuisine but not tagged so.
    await helpers.navigateTo('/?tag=italian');
    expect(await shownNames(page)).toEqual(['Neapolitan Pizza', RISOTTO].sort());
    // Of the recipes left, one is tagged rice.
    await expect(chip(page, 'tag', 'rice').locator('.facet-count')).toHaveText('1');
    // Neither is tagged thai, so picking it would empty the page.
    await expect(chip(page, 'tag', 'thai')).toBeHidden();

    await chip(page, 'tag', 'rice').click();
    expect(await shownNames(page)).toEqual([RISOTTO]);
  });

  test('filters of different kinds all apply', async ({ page }) => {
    await helpers.navigateTo('/?cuisine=italian&diet=vegetarian');
    expect(await shownNames(page)).toEqual([RISOTTO]);
  });

  test('a value no chip offers is ignored', async ({ page }) => {
    await helpers.navigateTo('/');
    const all = await shownNames(page);
    await helpers.navigateTo('/?cuisine=martian');
    expect(await shownNames(page)).toEqual(all);
    await expect(page.locator('#filter-clear')).toBeHidden();
  });

  test('URL values match ignoring case and surrounding spaces', async ({ page }) => {
    await helpers.navigateTo('/?cuisine=Thai%20');
    await expect(chip(page, 'cuisine', 'thai')).toHaveAttribute('aria-pressed', 'true');
    expect(await shownNames(page)).toEqual(['Thai Green Curry']);
  });

  test('can make now keeps the cards the pantry covers', async ({ page }) => {
    await helpers.navigateTo('/');
    const cookable = await page
      .locator('#recipes-grid [data-type="recipe"][data-cookable]')
      .evaluateAll((els) => els.map((el) => el.getAttribute('data-name') ?? '').sort());
    await expect(chip(page, 'cookable', 'yes').locator('.facet-count')).toHaveText(
      String(cookable.length),
    );
    // The pantry specs edit the seed's pantry as they run, so this one takes
    // whatever it covers: nothing hides the filter, anything is what it keeps.
    if (cookable.length === 0) {
      await expect(page.locator('#recipe-filters [data-filter-group="cookable"]')).toBeHidden();
      return;
    }
    await chip(page, 'cookable', 'yes').click();
    expect(await shownNames(page)).toEqual(cookable);
  });
});
