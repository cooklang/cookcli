import { test, expect, Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

// The nutrition dashboard of a recipe page and of its card in the recipe list.
// Each test writes a recipe of its own, so the figures do not depend on `./seed`.

// Values per serving, for 2 servings. The sodium is written with its unit: it
// is converted, and shown as salt under the EU (0.4 g x 2.5 = 1 g a serving).
const RECIPE = `---
servings: 2
weight: 600g
nutrition:
  calories: 400
  fatContent: 20
  saturatedFatContent: 5
  carbohydrateContent: 40
  sugarContent: 8
  fiberContent: 6
  proteinContent: 15
  sodium: 0.4 g
  vitaminD: 12
  iron: 4
---

Mix the @flour{100%g} and the @eggs{2}.
`;

test.describe('Nutrition dashboard', () => {
  // One file a test: they run side by side.
  let name: string;

  test.beforeEach(async ({ page, request }, testInfo) => {
    name = `E2E Nutrition ${testInfo.workerIndex}-${Date.now()}`;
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

  const card = (page: Page, key: string) => page.locator(`.nutri-card[data-key="${key}"]`).first();
  const macro = (page: Page, kind: string) => page.locator(`.nutri-macros [data-pick="${kind}"]`);
  const row = (page: Page, key: string) => page.locator(`#nutrition-table tbody tr[data-key="${key}"]`);
  const bubble = (page: Page) => page.locator('#nutrition-tip');

  async function openTable(page: Page) {
    await page.getByRole('button', { name: 'More info' }).click();
    await page.getByRole('button', { name: 'Expand all' }).click();
  }

  // Scrolling hides a bubble, and its event arrives a frame late: bring the row
  // into view and let that frame pass before pointing at its name.
  async function pointAtRow(page: Page, key: string) {
    const label = row(page, key).locator('.nutri-label');
    await label.evaluate(async element => {
      element.scrollIntoView({ block: 'center' });
      await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
    });
    await label.hover();
  }

  test('sums up the servings chosen', async ({ page }) => {
    await expect(page.locator('.nutri-ring-mid b')).toHaveText('800');
    // the carbohydrates without the fibre, as the EU gives them
    await expect(macro(page, 'carb')).toContainText('68.0 g');
    await expect(macro(page, 'fat')).toContainText('40.0 g');
    // a card shows the figure its rating is made on: per 100 g under the EU
    // (2 g of salt in 600 g), so the servings chosen do not change it
    await expect(card(page, 'salt')).toContainText('0.33 g');

    await page.goto(`${page.url()}?servings=4`);
    await expect(page.locator('.nutri-ring-mid b')).toHaveText('1600');
    await expect(card(page, 'salt')).toContainText('0.33 g');
  });

  test('opens the full table with its three columns', async ({ page }) => {
    await expect(page.locator('#nutrition-table')).toBeHidden();
    await openTable(page);

    const vitamin = row(page, 'vitaminD');
    await expect(vitamin.locator('.nutri-c-p100')).toHaveText('4.0 µg');
    await expect(vitamin.locator('.nutri-c-ps')).toContainText('12.0 µg');
    await expect(vitamin.locator('.nutri-c-tot')).toHaveText('24.0 µg');

    await page.getByRole('button', { name: 'Less info' }).click();
    await expect(page.locator('#nutrition-table')).toBeHidden();
  });

  test('explains a nutrient under the pointer', async ({ page }) => {
    await openTable(page);
    await pointAtRow(page, 'vitaminD');

    await expect(bubble(page)).toBeVisible();
    await expect(bubble(page)).toContainText('Vitamin D');
    await expect(bubble(page)).toContainText('What it is for');
    await expect(bubble(page)).toContainText('Reference intake (European Union): 5 µg per day.');
    await expect(bubble(page)).toContainText('Source: NHS, Vitamin D');

    await page.keyboard.press('Escape');
    await expect(bubble(page)).toBeHidden();
  });

  test('explains a nutrient to the keyboard', async ({ page }) => {
    await card(page, 'saturatedFatContent').focus();
    await expect(bubble(page)).toContainText('Saturated fat');
    await expect(card(page, 'saturatedFatContent')).toHaveAttribute('aria-describedby', 'nutrition-tip');
  });

  test('shows the weight and the share of a slice of the donut', async ({ page }) => {
    // a point on the stroke of the circle, not its bounding box
    await page.locator('.nutri-arc-fat').first().dispatchEvent('mouseenter', { clientX: 200, clientY: 300 });
    await expect(bubble(page)).toContainText('Fat');
    await expect(bubble(page)).toContainText('40.0 g');
  });

  test('highlights what belongs to a macro', async ({ page }) => {
    const fat = macro(page, 'fat');
    await fat.focus();
    await page.keyboard.press('Enter');

    await expect(fat).toHaveAttribute('aria-pressed', 'true');
    await expect(card(page, 'saturatedFatContent')).toHaveClass(/nutri-hl/);
    await expect(card(page, 'sugarContent')).toHaveClass(/nutri-dim/);

    await page.keyboard.press('Escape');
    await expect(fat).toHaveAttribute('aria-pressed', 'false');
    await expect(card(page, 'sugarContent')).not.toHaveClass(/nutri-dim/);
  });

  test('follows the standard chosen above the table', async ({ page }) => {
    await openTable(page);
    await page.locator('.nutri-pick').selectOption('us');

    // the US gives the sodium, per serving as its daily value is, and counts
    // the fibre in the carbohydrates
    await expect(card(page, 'sodiumContent')).toContainText('400 mg');
    await expect(macro(page, 'carb')).toContainText('80.0 g');
    // the table stays open across the reload
    await expect(row(page, 'vitaminD')).toBeVisible();
  });

  test('shows one column of values on a phone', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await openTable(page);
    const vitamin = row(page, 'vitaminD');
    await expect(vitamin.locator('.nutri-c-tot')).toBeVisible();
    await expect(vitamin.locator('.nutri-c-ps')).toBeHidden();

    await page.getByRole('radio', { name: 'per serving' }).click();
    await expect(vitamin.locator('.nutri-c-ps')).toBeVisible();
    await expect(vitamin.locator('.nutri-c-tot')).toBeHidden();
  });

  test('puts the donut on the card of the recipe list', async ({ page }) => {
    await page.goto('/');
    const summary = page.locator('.recipe-card').filter({ hasText: name }).locator('.nutri-list');
    await expect(summary.locator('.nutri-ring-mid b')).toHaveText('400');
    await expect(summary).toContainText('20.0 g');
  });

  for (const standard of ['eu', 'us', 'uk']) {
    for (const theme of ['light', 'dark']) {
      test(`has no accessibility violations (${standard}, ${theme})`, async ({ page, context, baseURL }) => {
        await context.addCookies([{ name: 'cook_standard', value: standard, url: baseURL! }]);
        await context.addInitScript(value => localStorage.setItem('theme', value), theme);
        await page.reload();
        await openTable(page);
        await pointAtRow(page, 'vitaminD');
        await expect(bubble(page)).toBeVisible();

        const results = await new AxeBuilder({ page })
          .include('.nutri')
          .withTags(['wcag2a', 'wcag2aa'])
          .analyze();

        expect(results.violations).toEqual([]);
      });
    }
  }
});
