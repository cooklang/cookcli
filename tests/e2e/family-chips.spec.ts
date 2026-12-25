import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

// A metadata family (file:, allergens:, any other list) is one chip in the row of pills, and a bubble
// lists every entry. Each test writes a recipe of its own, so it does not depend on `./seed`.

const RECIPE = `---
servings: 2
allergens: [eggs, soy, sesame, fish]
occasions: [birthday, picnic, brunch]
file:
  created-at: 2026-08-20
  created-by: Yannick
  modified-at: 2026-08-24
  modified-by: Yannick
---

Mix the @flour{100%g} and the @eggs{2}.
`;

test.describe('Metadata family chips', () => {
  let name: string;

  test.beforeEach(async ({ page, request }, testInfo) => {
    name = `E2E Chips ${testInfo.workerIndex}-${Date.now()}`;
    const response = await request.put(`/api/recipes/${encodeURIComponent(name)}.cook`, {
      data: RECIPE,
      headers: { 'content-type': 'text/plain' },
    });
    expect(response.ok()).toBeTruthy();
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
  });

  test.afterEach(async ({ request }) => {
    await request.delete(`/api/recipes/${encodeURIComponent(name)}.cook`);
  });

  const chip = (page: import('@playwright/test').Page, text: string) =>
    page.locator('.list-chip').filter({ hasText: text });

  test('shows one chip a family, with its short text', async ({ page }) => {
    // the allergens are written on the chip: they are safety information
    await expect(chip(page, 'Allergens')).toContainText('eggs, soy +2');
    // the file says its last change, with no name of the family
    await expect(chip(page, 'Modified')).toContainText('2026-08-24');
    // any other list: the first entry and how many others there are
    await expect(chip(page, 'Occasions')).toContainText('birthday +2');
    // and no framed card for them
    await expect(page.locator('.panel-frame')).toHaveCount(0);
  });

  test('opens a bubble with every entry on hover, that the pointer can reach', async ({ page }) => {
    const wrap = page.locator('.list-chip-wrap').filter({ hasText: 'Allergens' });
    const tip = wrap.locator('.list-chip-tip');
    await expect(tip).toBeHidden();
    const box = (await wrap.locator('.list-chip').boundingBox())!;
    await page.mouse.move(box.x + 20, box.y + box.height / 2);
    await expect(tip).toBeVisible();
    for (const entry of ['eggs', 'soy', 'sesame', 'fish']) await expect(tip).toContainText(entry);
    // down into the bubble, in small steps, across the gap, as a hand does
    const tipBox = (await tip.boundingBox())!;
    await page.mouse.move(tipBox.x + 30, tipBox.y + tipBox.height / 2, { steps: 12 });
    await expect(tip).toBeVisible();
    await page.mouse.move(0, 0);
    await expect(tip).toBeHidden();
  });

  test('a click keeps the bubble open, another click or Escape closes it', async ({ page }) => {
    const wrap = page.locator('.list-chip-wrap').filter({ hasText: 'Modified' });
    const button = wrap.locator('.list-chip');
    const tip = wrap.locator('.list-chip-tip');
    await button.click();
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    await page.mouse.move(0, 0);
    await expect(tip).toBeVisible();
    await expect(tip).toContainText('2026-08-20');
    await expect(tip).toContainText('2026-08-24');
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(button).toHaveAttribute('aria-expanded', 'false');

    await button.click();
    await expect(tip).toBeVisible();
    await page.locator('h1').click();
    await expect(tip).toBeHidden();
  });

  test('opens one bubble at a time', async ({ page }) => {
    const first = page.locator('.list-chip-wrap').filter({ hasText: 'Allergens' });
    const second = page.locator('.list-chip-wrap').filter({ hasText: 'Occasions' });
    await first.locator('.list-chip').click();
    await expect(first.locator('.list-chip-tip')).toBeVisible();
    await second.locator('.list-chip').click();
    await page.mouse.move(0, 0);
    await expect(second.locator('.list-chip-tip')).toBeVisible();
    await expect(first.locator('.list-chip-tip')).toBeHidden();
  });

  test('has no accessibility violations, bubble open', async ({ page }) => {
    await page.locator('.list-chip').filter({ hasText: 'Allergens' }).click();
    const results = await new AxeBuilder({ page }).include('.list-chip-wrap').analyze();
    expect(results.violations).toEqual([]);
  });
});

// What the recipe writes must reach the page as it is written, and the bubble must behave the same for the
// pointer, the keyboard and a tap, on a phone as well. Each test writes the recipe it needs.
test.describe('Metadata family chips, edge cases', () => {
  const written: string[] = [];

  async function write(
    request: import('@playwright/test').APIRequestContext,
    page: import('@playwright/test').Page,
    front: string,
  ) {
    const name = `E2E Chips edge ${written.length}-${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
    written.push(name);
    const response = await request.put(`/api/recipes/${encodeURIComponent(name)}.cook`, {
      data: `---\nservings: 2\n${front}\n---\n\nMix the @flour{100%g}.\n`,
      headers: { 'content-type': 'text/plain' },
    });
    expect(response.ok()).toBeTruthy();
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
  }

  test.afterEach(async ({ request }) => {
    for (const name of written.splice(0)) {
      await request.delete(`/api/recipes/${encodeURIComponent(name)}.cook`);
    }
  });

  const wrapOf = (page: import('@playwright/test').Page, text: string) =>
    page.locator('.list-chip-wrap').filter({ hasText: text });

  test('loses no entry, whatever its shape', async ({ page, request }) => {
    await write(
      request,
      page,
      [
        'allergens: [eggs, {milk: traces}, soy]',
        'crossed: {eggs: true, nuts: true, gluten: traces}',
        'declared: {contains: [eggs, soy], may-contain: [nuts]}',
        'years: [2024, 2025]',
      ].join('\n'),
    );
    // a mapping in a list is an entry, and the count of the others includes it
    await expect(wrapOf(page, 'Allergens').locator('.list-chip')).toContainText('eggs, milk: traces +1');
    await wrapOf(page, 'Allergens').locator('.list-chip').click();
    await expect(wrapOf(page, 'Allergens').locator('.list-chip-entry')).toHaveText([
      'eggs',
      'milk: traces',
      'soy',
    ]);
    // a boolean is written, not dropped
    await expect(wrapOf(page, 'Crossed').locator('.list-chip')).toContainText('eggs: true +2');
    await wrapOf(page, 'Crossed').locator('.list-chip').click();
    await expect(wrapOf(page, 'Crossed').locator('.list-chip-entry')).toHaveText([
      'eggs: true',
      'nuts: true',
      'gluten: traces',
    ]);
    // a list in a mapping is written out: the family has a chip
    await wrapOf(page, 'Declared').locator('.list-chip').click();
    await expect(wrapOf(page, 'Declared').locator('.list-chip-entry')).toHaveText([
      'contains: eggs, soy',
      'may-contain: nuts',
    ]);
    // numbers in a list too
    await expect(wrapOf(page, 'Years').locator('.list-chip')).toContainText('2024 +1');
  });

  test('writes the values as the recipe does', async ({ page, request }) => {
    await write(
      request,
      page,
      [
        'grains: ["100% whole wheat", "258%kcal"]',
        'bake: {hydration: 75%, rating: 4.5}',
        'file: {modified-at: 2026-08-24, reviewed: 4.5}',
      ].join('\n'),
    );
    // only `258%kcal` is an amount; a `%` anywhere else is text
    await wrapOf(page, 'Grains').locator('.list-chip').click();
    await expect(wrapOf(page, 'Grains').locator('.list-chip-entry')).toHaveText([
      '100% whole wheat',
      '258 kcal',
    ]);
    // a decimal is not turned into a fraction
    await wrapOf(page, 'Bake').locator('.list-chip').click();
    await expect(wrapOf(page, 'Bake').locator('.list-chip-entry')).toHaveText([
      'hydration: 75%',
      'rating: 4.5',
    ]);
    await wrapOf(page, 'Modified').locator('.list-chip').click();
    await expect(wrapOf(page, 'Modified').locator('.list-chip-entry').last()).toHaveText('reviewed: 4.5');
  });

  test('keeps every bubble on the screen of a phone, in both directions of writing', async ({
    page,
    request,
  }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    await write(
      request,
      page,
      [
        'ab: [one]',
        'cd: [two]',
        'ef: [three]',
        'allergens: [eggs, soy, sesame, fish, peanuts, tree nuts, wheat, celery, mustard, lupin]',
      ].join('\n'),
    );
    for (const dir of ['ltr', 'rtl']) {
      await page.evaluate((d) => {
        document.documentElement.dir = d;
      }, dir);
      const count = await page.locator('.list-chip').count();
      expect(count).toBeGreaterThanOrEqual(4);
      for (let i = 0; i < count; i++) {
        const button = page.locator('.list-chip').nth(i);
        await button.click();
        const tip = page.locator('.list-chip-wrap.is-open .list-chip-tip');
        await expect(tip).toBeVisible();
        const box = (await tip.boundingBox())!;
        expect(box.x, `${dir} chip ${i}: left edge`).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width, `${dir} chip ${i}: right edge`).toBeLessThanOrEqual(390);
        const wide = await page.evaluate(
          () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
        );
        expect(wide, `${dir} chip ${i}: the page scrolls sideways`).toBe(false);
        await page.keyboard.press('Escape');
      }
    }
  });

  test('keeps the name of the family whole next to a long entry on a phone', async ({ page, request }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    await write(
      request,
      page,
      'occasions: [a long first entry that wants all the room of the row and more than that]',
    );
    const label = wrapOf(page, 'Occasions').locator('.list-chip-label');
    await expect(label).toBeVisible();
    const [scroll, client, rects] = await label.evaluate((el) => [
      el.scrollWidth,
      el.clientWidth,
      el.getClientRects().length,
    ]);
    expect(scroll).toBeLessThanOrEqual(client);
    expect(rects).toBe(1);
    await expect(label).toHaveCSS('white-space', 'nowrap');
  });

  test('Escape closes the bubble while the pointer is over the chip', async ({ page, request }) => {
    await write(request, page, 'allergens: [eggs, soy]');
    const wrap = wrapOf(page, 'Allergens');
    const button = wrap.locator('.list-chip');
    const tip = wrap.locator('.list-chip-tip');
    const box = (await button.boundingBox())!;
    await page.mouse.move(box.x + 20, box.y + box.height / 2);
    await expect(tip).toBeVisible();
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(button).toHaveAttribute('aria-expanded', 'false');
    // it opens again once the pointer has left and come back
    await page.mouse.move(0, 0);
    await page.mouse.move(box.x + 20, box.y + box.height / 2);
    await expect(tip).toBeVisible();
  });

  test('the keyboard reaches the links of a bubble, and Escape gives the focus back', async ({
    page,
    request,
  }) => {
    await write(request, page, 'links: ["https://example.com/a", "https://example.org/b"]');
    const wrap = wrapOf(page, 'Links');
    const button = wrap.locator('.list-chip');
    const tip = wrap.locator('.list-chip-tip');
    const onChip = () =>
      page.evaluate(() => {
        const a = document.activeElement;
        return !!a && a.matches('[data-list-chip]') && (a.textContent || '').includes('Links');
      });
    for (let i = 0; i < 20 && !(await onChip()); i++) await page.keyboard.press('Tab');
    expect(await onChip()).toBe(true);
    // focus alone opens it, and says so
    await expect(tip).toBeVisible();
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    // Tab goes on into the bubble, which stays open
    await page.keyboard.press('Tab');
    await expect(tip.locator('a').first()).toBeFocused();
    await expect(tip).toBeVisible();
    // Escape closes it and the focus is not lost with it
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(button).toBeFocused();
    await expect(button).toHaveAttribute('aria-expanded', 'false');
  });

  test('a bubble open by a click closes when the pointer goes to another chip', async ({ page, request }) => {
    await write(request, page, 'allergens: [eggs, soy]\noccasions: [birthday, picnic]');
    const first = wrapOf(page, 'Allergens');
    const second = wrapOf(page, 'Occasions');
    await first.locator('.list-chip').click();
    await expect(first.locator('.list-chip-tip')).toBeVisible();
    const box = (await second.locator('.list-chip').boundingBox())!;
    await page.mouse.move(box.x + 20, box.y + box.height / 2);
    await expect(second.locator('.list-chip-tip')).toBeVisible();
    await expect(first.locator('.list-chip-tip')).toBeHidden();
    await expect(page.locator('.list-chip-wrap.is-open')).toHaveCount(1);
  });

  test('prints the allergens in full and leaves the other chips out', async ({ page, request }) => {
    await write(request, page, 'allergens: [eggs, soy, sesame, fish]\noccasions: [birthday, picnic]');
    await page.emulateMedia({ media: 'print' });
    const printed = page.locator('.list-chip-printed');
    await expect(printed).toBeVisible();
    await expect(printed).toContainText('Allergens');
    for (const entry of ['eggs', 'soy', 'sesame', 'fish']) await expect(printed).toContainText(entry);
    await expect(page.locator('.list-chip').first()).toBeHidden();
    await expect(wrapOf(page, 'Occasions')).toBeHidden();
  });
});
