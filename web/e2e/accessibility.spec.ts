import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

async function scan(page: Page, where: string) {
  const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
  expect(violations.map((v) => `${where}: ${v.id} ${v.nodes.map((n) => n.target.join(' ')).slice(0, 3).join(', ')}`)).toEqual([]);
}

test('outline, evidence, screen and sources have no WCAG A or AA violations', async ({ page }) => {
  await page.goto('./');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await scan(page, 'outline');
  const mobile = (page.viewportSize()?.width ?? 1440) <= 900;
  if (mobile) await page.getByRole('group', { name: 'View' }).getByRole('button', { name: 'Evidence' }).click();
  await page.locator('[data-key="v-supports"]').click();
  await page.locator('.just-bound p').evaluateAll((nodes) => nodes.forEach((n) => n.getAnimations().forEach((a) => a.finish())));
  await scan(page, 'bound');
  await page.getByRole('button', { name: 'Bid screen' }).click();
  await scan(page, 'screen');
  await page.getByRole('button', { name: 'Sources' }).click();
  await scan(page, 'sources');
});
