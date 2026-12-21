import { test, expect } from '@playwright/test';
import { TestHelpers } from '../fixtures/test-helpers';

// The seed tags Risotto, Caprese (in Salads/) and Neapolitan Pizza `italian`.
test.describe('Tag pages', () => {
  let helpers: TestHelpers;

  test.beforeEach(async ({ page }) => {
    helpers = new TestHelpers(page);
  });

  test('a tag on a recipe opens every recipe carrying it', async ({ page }) => {
    await helpers.navigateTo('/recipe/Risotto');
    await page.getByRole('link', { name: '#italian', exact: true }).click();

    await expect(page).toHaveURL(/\/tag\/italian$/);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('#italian');
    const cards = page.locator('#recipes-grid [data-type="recipe"]');
    await expect(cards).toHaveCount(3);
    const caprese = cards.filter({ hasText: 'Caprese' });
    await expect(caprese).toContainText('Salads/');

    await caprese.click();
    await expect(page).toHaveURL(/\/recipe\/Salads\/Caprese$/);
  });

  test('the listing links the index of every tag', async ({ page }) => {
    await helpers.navigateTo('/');
    await page.locator('#all-tags').click();

    await expect(page).toHaveURL(/\/tags$/);
    const italian = page.locator('#tags-list a', { hasText: '#italian' });
    await expect(italian).toContainText('3');
    await italian.click();
    await expect(page).toHaveURL(/\/tag\/italian$/);
  });

  test('a tag page narrows down by a second tag, kept in the URL', async ({ page }) => {
    await helpers.navigateTo('/tag/italian');
    const cards = page.locator('#recipes-grid [data-type="recipe"]:visible');
    await expect(cards).toHaveCount(3);

    const quick = page.locator('#tag-refine .facet-chip', { hasText: '#quick' });
    await quick.click();
    await expect(quick).toHaveAttribute('aria-pressed', 'true');
    await expect(cards).toHaveCount(1);
    await expect(cards.first()).toContainText('Caprese');
    await expect(page).toHaveURL(/\/tag\/italian\?and=quick$/);
    await expect(page.locator('#tag-count')).toHaveText('1 recipe');
    // Tags no recipe left carries are not offered.
    await expect(page.locator('#tag-refine .facet-chip', { hasText: '#pizza' })).toBeHidden();
    // The card brings the chosen tag forward, marked.
    await expect(cards.first().locator('.tag.tag-active')).toHaveText(['italian', 'quick']);

    await page.reload();
    await expect(cards).toHaveCount(1);

    await page.locator('#refine-clear').click();
    await expect(cards).toHaveCount(3);
    await expect(page).toHaveURL(/\/tag\/italian$/);
    await expect(page.locator('#tag-count')).toHaveText('3 recipes');
  });

  test('a tag page picks one of its recipes', async ({ page }) => {
    await helpers.navigateTo('/tag/italian');
    await page.locator('#pick-recipe').click();
    await expect(page).toHaveURL(/\/recipe\/(Salads\/Caprese|Risotto|Neapolitan%20Pizza)$/);
  });

  test('the index filters and orders every tag', async ({ page }) => {
    await helpers.navigateTo('/tags');
    await expect(page.locator('#tag-collections .collection-card').first()).toContainText('#italian');

    await page.locator('#tags-filter').fill('ITA');
    await expect(page.locator('#tags-list li:visible')).toHaveText(['#italian 3']);
    await page.locator('#tags-filter').fill('');

    await page.locator('#tags-order [data-order="count"]').click();
    await expect(page.locator('#tags-list')).toBeHidden();
    await expect(page.locator('#tags-by-count li').first()).toContainText('#italian');
  });
});
