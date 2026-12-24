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
