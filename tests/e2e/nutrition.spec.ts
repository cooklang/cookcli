import { test, expect, Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

// The nutrition of a recipe: a chip on its page, the dashboard on a page of its own, and the donut
// on its card in the recipe list. Each test writes a recipe of its own, so the figures do not
// depend on `./seed`.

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
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
  });

  test.afterEach(async ({ request }) => {
    await request.delete(`/api/recipes/${encodeURIComponent(name)}.cook`);
  });

  const card = (page: Page, key: string) => page.locator(`.nutri-card[data-key="${key}"]`).first();
  const macro = (page: Page, kind: string) => page.locator(`.nutri-macros [data-pick="${kind}"]`);
  const row = (page: Page, key: string) => page.locator(`#nutrition-table tbody tr[data-key="${key}"]`);
  const bubble = (page: Page) => page.locator('#nutrition-tip');

  async function expandAll(page: Page) {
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

  test('shows the full table with its three columns, open from the start', async ({ page }) => {
    await expect(page.locator('#nutrition-table')).toBeVisible();
    await expect(page.getByRole('button', { name: 'More info' })).toHaveCount(0);
    await expandAll(page);

    const vitamin = row(page, 'vitaminD');
    await expect(vitamin.locator('.nutri-c-p100')).toHaveText('4.0 µg');
    await expect(vitamin.locator('.nutri-c-ps')).toContainText('12.0 µg');
    await expect(vitamin.locator('.nutri-c-tot')).toHaveText('24.0 µg');
  });

  test('explains a nutrient under the pointer', async ({ page }) => {
    await expandAll(page);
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
    await expandAll(page);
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
    await expandAll(page);
    const vitamin = row(page, 'vitaminD');
    await expect(vitamin.locator('.nutri-c-tot')).toBeVisible();
    await expect(vitamin.locator('.nutri-c-ps')).toBeHidden();

    await page.getByRole('radio', { name: 'per serving' }).click();
    await expect(vitamin.locator('.nutri-c-ps')).toBeVisible();
    await expect(vitamin.locator('.nutri-c-tot')).toBeHidden();
  });

  test('leaves a chip on the recipe page, which opens the page and comes back', async ({ page }) => {
    const recipe = `/recipe/${encodeURIComponent(name)}.cook`;
    await page.goto(recipe);
    // the energy of a serving and the worst rating (no warning under the EU: the vitamin D is
    // well present), not the table
    const chip = page.locator('.family-chip');
    await expect(chip).toContainText('400 kcal');
    await expect(chip).toContainText('well present');
    await expect(page.locator('#nutrition-table')).toHaveCount(0);

    await chip.click();
    await expect(page).toHaveURL(new RegExp(`/detail/nutrition/${encodeURIComponent(name)}`));
    await expect(page.locator('#nutrition-table')).toBeVisible();
    await page.getByRole('link', { name: 'Back to the recipe' }).click();
    await expect(page).toHaveURL(new RegExp(`/recipe/${encodeURIComponent(name)}`));
  });

  test('opens the page at the servings the recipe page was at', async ({ page }) => {
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook?servings=4`);
    await page.locator('.family-chip').click();
    await expect(page).toHaveURL(/servings=4/);
    await expect(page.locator('.nutri-ring-mid b')).toHaveText('1600');
    await page.getByRole('link', { name: 'Back to the recipe' }).click();
    await expect(page).toHaveURL(/servings=4/);
  });

  test('says a little more in a bubble on the chip, to the pointer and the keyboard', async ({ page }) => {
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
    const tip = page.locator('.family-chip-tip');
    await expect(tip).toBeHidden();
    await page.locator('.family-chip').hover();
    await expect(tip).toBeVisible();
    // everything in the bubble is for one serving, like the energy on the chip
    await expect(tip).toContainText('per serving');
    await expect(tip.locator('.family-chip-tip-macros')).toContainText('20.0 g');
    await expect(tip.locator('.family-chip-tip-macros')).not.toContainText('40.0 g');
    await expect(tip).toContainText('Open the nutrition details');

    await page.mouse.move(0, 0);
    await expect(tip).toBeHidden();
    await page.locator('.family-chip').focus();
    await expect(tip).toBeVisible();
  });

  test('opens the page from the bubble, which the pointer can reach', async ({ page }) => {
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
    const tip = page.locator('.family-chip-tip');
    const chipBox = await page.locator('.family-chip').boundingBox();
    await page.mouse.move(chipBox!.x + 20, chipBox!.y + chipBox!.height / 2);
    await expect(tip).toBeVisible();
    // down to the bubble in small steps, across the gap, as a hand does
    const tipBox = await tip.boundingBox();
    await page.mouse.move(tipBox!.x + 40, tipBox!.y + tipBox!.height - 12, { steps: 12 });
    await expect(tip).toBeVisible();
    await page.mouse.click(tipBox!.x + 40, tipBox!.y + tipBox!.height - 12);
    await expect(page).toHaveURL(/\/detail\/nutrition\//);
  });

  test('keeps the bubble on the screen of a phone, whichever way the page is written, and Escape closes it', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
    const tip = page.locator('.family-chip-tip');
    for (const dir of ['ltr', 'rtl']) {
      await page.evaluate(d => {
        document.documentElement.dir = d;
      }, dir);
      await page.mouse.move(0, 0);
      const chipBox = (await page.locator('.family-chip').boundingBox())!;
      await page.mouse.move(chipBox.x + 20, chipBox.y + chipBox.height / 2);
      await expect(tip).toBeVisible();
      const box = (await tip.boundingBox())!;
      expect(box.x, `${dir}: left edge`).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width, `${dir}: right edge`).toBeLessThanOrEqual(390);
      const wide = await page.evaluate(
        () => document.documentElement.scrollWidth > document.documentElement.clientWidth,
      );
      expect(wide, `${dir}: the page scrolls sideways`).toBe(false);
      // Escape closes it with the pointer still over the chip
      await page.keyboard.press('Escape');
      await expect(tip).toBeHidden();
    }
  });

  test('the keyboard reaches the link of the bubble, and Escape gives the focus back', async ({ page }) => {
    await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
    const chip = page.locator('.family-chip');
    const tip = page.locator('.family-chip-tip');
    const on = (selector: string) => page.evaluate(s => !!document.activeElement?.matches(s), selector);
    for (let i = 0; i < 20 && !(await on('.family-chip')); i++) await page.keyboard.press('Tab');
    expect(await on('.family-chip')).toBe(true);
    await expect(tip).toBeVisible();
    // Tab goes on into the bubble, which stays open
    await page.keyboard.press('Tab');
    await expect(tip.locator('.family-chip-open')).toBeFocused();
    await expect(tip).toBeVisible();
    // Escape closes it and the focus is not lost with it
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(chip).toBeFocused();
  });

  test('puts the chip, in little, on the card of the recipe list', async ({ page }) => {
    await page.goto('/');
    const card = page.locator('.recipe-card').filter({ hasText: name });
    // the energy of a serving and the rating, as on the recipe page, not the macros
    const chip = card.locator('.family-chip-card');
    await expect(chip).toContainText('400');
    await expect(chip).toContainText('kcal');
    await expect(chip).toContainText('well present');
    await expect(card.locator('.nutri-macros')).toHaveCount(0);
    // the card is the link: no link inside it
    await expect(card.locator('a')).toHaveCount(0);
  });

  for (const standard of ['eu', 'us', 'uk']) {
    for (const theme of ['light', 'dark']) {
      test(`has no accessibility violations (${standard}, ${theme})`, async ({ page, context, baseURL }) => {
        await context.addCookies([{ name: 'cook_standard', value: standard, url: baseURL! }]);
        await context.addInitScript(value => localStorage.setItem('theme', value), theme);
        await page.reload();
        await expandAll(page);
        await pointAtRow(page, 'vitaminD');
        await expect(bubble(page)).toBeVisible();

        const results = await new AxeBuilder({ page })
          .include('.nutri')
          .withTags(['wcag2a', 'wcag2aa'])
          .analyze();

        expect(results.violations).toEqual([]);
      });

      test(`has no accessibility violations on the chip and its bubble (${standard}, ${theme})`, async ({ page, context, baseURL }) => {
        await context.addCookies([{ name: 'cook_standard', value: standard, url: baseURL! }]);
        await context.addInitScript(value => localStorage.setItem('theme', value), theme);
        await page.goto(`/recipe/${encodeURIComponent(name)}.cook`);
        await page.locator('.family-chip').hover();
        await expect(page.locator('.family-chip-tip')).toBeVisible();

        const results = await new AxeBuilder({ page })
          .include('.family-chip-wrap')
          .withTags(['wcag2a', 'wcag2aa'])
          .analyze();

        expect(results.violations).toEqual([]);
      });
    }
  }
});

// The page on a phone and with the keyboard: what a reviewer found on a touch screen.
test.describe('Nutrition page on a phone and with the keyboard', () => {
  test.use({ viewport: { width: 390, height: 800 }, hasTouch: true, isMobile: true });
  let name: string;

  test.beforeEach(async ({ request }, testInfo) => {
    name = `E2E Nutrition touch ${testInfo.workerIndex}-${Date.now()}`;
    const response = await request.put(`/api/recipes/${encodeURIComponent(name)}.cook`, {
      data: `---
servings: 2
weight: 600g
nutrition:
  calories: 400
  fatContent: 20
  carbohydrateContent: 40
  proteinContent: 15
  vitaminD: 12
  servingSize: "1 large bowl with about two ladles of soup"
---

Mix the @flour{100%g}.
`,
      headers: { 'content-type': 'text/plain' },
    });
    expect(response.ok()).toBeTruthy();
  });

  test.afterEach(async ({ request }) => {
    await request.delete(`/api/recipes/${encodeURIComponent(name)}.cook`);
  });

  test('a tap opens the bubble of a card, the next tap closes it', async ({ page }) => {
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
    const bubble = page.locator('#nutrition-tip');
    const head = page.locator('.nutri-card[data-key] .nutri-card-head').first();
    await head.tap();
    await expect(bubble).toBeVisible();
    // it stays: the tap that opened it did not close it as well
    await page.waitForTimeout(300);
    await expect(bubble).toBeVisible();
    await head.tap();
    await expect(bubble).toBeHidden();
  });

  test('a tap on a slice of the donut shows its bubble and keeps it', async ({ page }) => {
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
    const bubble = page.locator('#nutrition-tip');
    // a tap on the stroke of the ring, at its right-hand side (the carbohydrates' arc starts at
    // the top and runs clockwise): the middle of the circle's box is empty
    const ring = (await page.locator('svg:has(.nutri-arc)').first().boundingBox())!;
    await page.touchscreen.tap(ring.x + ring.width / 2 + (15.9155 / 36) * ring.width, ring.y + ring.height / 2);
    await expect(bubble).toBeVisible();
    await page.waitForTimeout(300);
    await expect(bubble).toBeVisible();
    // a tap elsewhere closes it
    await page.locator('h1, .nutri-ring-mid').first().tap();
    await expect(bubble).toBeHidden();
  });

  test('a text field of the nutrition does not widen the page', async ({ page }) => {
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
    await expect(page.locator('.nutri-notes')).toBeVisible();
    const width = await page.evaluate(() => ({
      page: document.documentElement.scrollWidth,
      screen: document.documentElement.clientWidth,
    }));
    expect(width.page).toBeLessThanOrEqual(width.screen);
    const macros = await page.locator('.nutri-macros').first().boundingBox();
    expect(macros!.width).toBeGreaterThan(80);
  });

  test('the bubble of a row follows the keyboard when focus scrolls the page', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 420 }, baseURL });
    const page = await context.newPage();
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
    const bubble = page.locator('#nutrition-tip');
    let seen = 0;
    for (let i = 0; i < 60; i++) {
      await page.keyboard.press('Tab');
      // the scroll event comes a frame after the focus
      await page.evaluate(
        () => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))),
      );
      const onTip = await page.evaluate(() =>
        !!document.activeElement?.matches('.nutri-card[data-key], #nutrition-table tbody tr[data-key]'),
      );
      if (onTip) {
        seen += 1;
        await expect(bubble, `Tab ${i + 1}`).toBeVisible();
      }
    }
    expect(seen).toBeGreaterThan(3);
    await context.close();
  });

  test('a mouse left over the page does not close the bubble the keyboard opened', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ viewport: { width: 1000, height: 420 }, baseURL });
    const page = await context.newPage();
    await page.goto(`/detail/nutrition/${encodeURIComponent(name)}.cook`);
    await page.getByRole('button', { name: 'Expand all' }).click();
    const bubble = page.locator('#nutrition-tip');
    await page.locator('.nutri-card[data-key]').first().focus();
    const closed: string[] = [];
    let seen = 0;
    for (let i = 0; i < 60; i++) {
      await page.keyboard.press('Tab');
      // the hover events of the scroll come after its frame
      await page.waitForTimeout(100);
      const key = await page.evaluate(
        () =>
          document.activeElement?.matches('.nutri-card[data-key], #nutrition-table tbody tr[data-key]')
            ? document.activeElement.getAttribute('data-key')
            : null,
      );
      if (!key) continue;
      seen += 1;
      if (!(await bubble.isVisible())) closed.push(key);
    }
    expect(seen).toBeGreaterThan(3);
    expect(closed).toEqual([]);

    // the mouse opens them again as soon as it moves
    const label = page.locator('#nutrition-table tbody tr[data-key] .nutri-label').first();
    await label.scrollIntoViewIfNeeded();
    const box = (await label.boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y - 60);
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 5 });
    await expect(bubble).toBeVisible();
    await context.close();
  });
});
