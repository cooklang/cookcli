import { test, expect } from '@playwright/test';
import * as fs from 'node:fs';
import * as path from 'node:path';

// A throwaway recipe in its own folder, so nothing here touches a seed recipe.
const SEED_DIR = path.resolve(__dirname, '../../seed');
const RECIPE_DIR = path.join(SEED_DIR, 'E2E Diagnostics');
const RECIPE_FILE = path.join(RECIPE_DIR, 'Diagnostics Test.cook');
const EDIT_URL = '/edit/E2E Diagnostics/Diagnostics Test.cook';

// A recipe the language server already flags when it is opened: the second
// timer has no time. The first one is fine.
const WITH_PROBLEM = '---\nservings: 2\n---\n\nBoil @water{1%l} in a #pot for ~{25%minutes}, then rest for ~{}.\n';
const PROBLEM = '{}';

test.describe('Recipe editor diagnostics', () => {
  test.describe.configure({ mode: 'serial' });

  test.beforeAll(() => {
    fs.rmSync(RECIPE_DIR, { recursive: true, force: true });
    fs.mkdirSync(RECIPE_DIR, { recursive: true });
    fs.writeFileSync(RECIPE_FILE, WITH_PROBLEM);
  });

  test.afterAll(() => {
    fs.rmSync(RECIPE_DIR, { recursive: true, force: true });
  });

  test('underlines a problem as soon as the recipe opens, without typing', async ({ page }) => {
    await page.goto(EDIT_URL);
    await expect(page.locator('#editor-container .cm-editor')).toBeVisible();

    const range = page.locator('#editor-container .cm-lintRange').first();
    await expect(range).toBeVisible();
    await expect(range).toHaveText(PROBLEM);
  });

  test('keeps the underline on the same text after typing before it', async ({ page }) => {
    await page.goto(EDIT_URL);
    const range = page.locator('#editor-container .cm-lintRange').first();
    await expect(range).toHaveText(PROBLEM);

    await page.locator('#editor-container .cm-content').click();
    await page.keyboard.press('Control+Home');
    await page.keyboard.type('X');

    await expect(range).toHaveText(PROBLEM);
  });
});
