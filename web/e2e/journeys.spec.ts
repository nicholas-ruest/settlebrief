import { expect, test as base, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

// Every journey gets a fresh context (empty storage) and must produce no faults.
const test = base.extend<{ faults: string[] }>({
  faults: [async ({ page }, use) => {
    const faults: string[] = [];
    page.on('console', (m) => { if (m.type() === 'error') faults.push(m.text()); });
    page.on('pageerror', (e) => faults.push(String(e)));
    page.on('requestfailed', (r) => faults.push(`failed ${r.url()}`));
    page.on('response', (r) => { if (r.status() >= 400) faults.push(`${r.status()} ${r.url()}`); });
    await use(faults);
    expect(faults).toEqual([]);
  }, { auto: true }],
});

const mobile = (page: Page) => (page.viewportSize()?.width ?? 1440) <= 900;
async function pane(page: Page, name: 'Contents' | 'Outline' | 'Evidence') {
  if (mobile(page)) await page.getByRole('group', { name: 'View' }).getByRole('button', { name }).click();
}
const progress = (page: Page) => page.locator('.progress');
async function open(page: Page) {
  await page.goto('./');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Member Records Modernization');
}
async function exportItem(page: Page, name: string) {
  await page.locator('summary', { hasText: 'Export' }).click();
  const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name }).click()]);
  return readFile((await file.path())!);
}

test('build the whole outline, bind evidence and export it', async ({ page }) => {
  await open(page);
  await pane(page, 'Evidence');
  await page.locator('[data-key="v-supports"]').click();
  await expect(page.locator('.bound')).toContainText('E1 is now cited under R1-1');
  await pane(page, 'Outline');
  await expect(page.locator('#req-R1-1 blockquote')).toContainText('parallel run');
  await pane(page, 'Evidence');
  for (let step = 0; step < 20 && !(await page.locator('.done').isVisible()); step += 1) {
    const next = page.locator('[data-key="next"]');
    if (await next.isVisible()) await next.click();
    await page.locator('[data-key="v-supports"]').click();
  }
  await expect(page.locator('.done')).toContainText('outline is settled');
  await expect(progress(page)).toHaveText('Settled after reading 6, 7 you can skip');
  const word = await exportItem(page, 'Word outline (.docx)');
  expect(word.subarray(0, 2).toString()).toBe('PK');
  const markdown = (await exportItem(page, 'Markdown (.md)')).toString();
  expect(markdown).toContain('GAP: no eligible support');
  expect(markdown).not.toContain('UNREVIEWED');
});

test('bid screen names the blocker without any reading', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Bid screen' }).click();
  await pane(page, 'Outline');
  await expect(page.locator('.screen-line')).toContainText('Not ready to bid: R3-2');
  await expect(progress(page)).toHaveText('Settled after reading 0, 13 you can skip');
});

test('rejected input keeps the accepted outline', async ({ page }) => {
  await open(page);
  await pane(page, 'Evidence');
  await page.locator('[data-key="v-supports"]').click();
  const before = await progress(page).textContent();
  await page.getByRole('button', { name: 'Sources' }).click();
  await page.getByRole('textbox', { name: 'Solicitation text' }).fill('no headings <script>alert(1)</script>');
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.locator('.sources .error')).toContainText('no_sections');
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(progress(page)).toHaveText(before!);
  await page.locator('input[type=file]').setInputFiles({ name: 'bad.settlebrief', mimeType: 'application/octet-stream', buffer: Buffer.from('junk') });
  await expect(page.locator('.alert')).toContainText('Your work is unchanged');
  await expect(progress(page)).toHaveText(before!);
});

test('rule editor rejects a broken rule and applies a stricter one', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Sources' }).click();
  await page.getByRole('tab', { name: 'Eligibility rule' }).click();
  const editor = page.locator('.sources .monaco-editor');
  await expect(editor).toBeVisible();
  const replace = async (text: string) => {
    await editor.locator('.view-lines').click();
    // Monaco binds select-all by user agent, which may differ from the host OS.
    await page.keyboard.press('Control+a');
    await page.keyboard.press('Meta+a');
    await page.keyboard.press('Delete');
    await page.keyboard.insertText(text);
  };
  await replace('def eligible(req, ev):');
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.locator('.sources .error')).toContainText('bad_policy');
  await replace('def eligible(req, ev): return ev["year"] >= 2025');
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.locator('.sources')).toHaveCount(0);
  await expect(progress(page)).not.toHaveText('0 read, up to 13 still in play');
});

test('reload restores, undo reverts, a saved file reopens', async ({ page }) => {
  await open(page);
  await pane(page, 'Evidence');
  await page.locator('[data-key="v-supports"]').click();
  const judged = await progress(page).textContent();
  const saved = await exportItem(page, 'Save workspace file');
  await page.reload();
  await expect(progress(page)).toHaveText(judged!);
  await page.locator('summary', { hasText: 'Export' }).click();
  await page.getByRole('button', { name: 'Start over with the sample' }).click();
  await expect(progress(page)).toHaveText('0 read, up to 13 still in play');
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(progress(page)).toHaveText(judged!);
  await page.locator('summary', { hasText: 'Export' }).click();
  await page.getByRole('button', { name: 'Start over with the sample' }).click();
  await page.locator('input[type=file]').setInputFiles({ name: 'mine.settlebrief', mimeType: 'application/octet-stream', buffer: saved });
  await expect(progress(page)).toHaveText(judged!);
});

test('keyboard, reduced motion and no sideways scroll', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await open(page);
  await page.keyboard.press('Tab');
  await expect(page.locator('.skip')).toBeFocused();
  await pane(page, 'Evidence');
  await page.keyboard.press('3');
  await expect(progress(page)).toHaveText('0 read, up to 13 still in play');
  await page.locator('[data-key="v-supports"]').focus();
  await page.keyboard.press('1');
  await expect(page.locator('.bound')).toBeVisible();
  await expect(page.locator('[data-key="next"]')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('aside h2')).toContainText('R1-2');
  await pane(page, 'Outline');
  expect(await page.locator('.just-bound p').count()).toBe(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
});

test('unreadable saved work is kept, not overwritten', async ({ page }) => {
  await open(page);
  await page.evaluate(() => localStorage.setItem('settlebrief.v1', 'U0JSRjFnYXJiYWdl'));
  await page.reload();
  await expect(page.locator('.alert')).toContainText('unreadable copy was kept');
  expect(await page.evaluate(() => localStorage.getItem('settlebrief.v1.unreadable'))).toBe('U0JSRjFnYXJiYWdl');
});

test('a note survives and the click that saved it still works', async ({ page }) => {
  await open(page);
  await pane(page, 'Outline');
  await page.getByRole('textbox', { name: 'Response note' }).fill('é'.repeat(1500));
  await page.getByRole('button', { name: 'Bid screen' }).click();
  await expect(page.getByRole('button', { name: 'Bid screen' })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('textbox', { name: 'Response note' })).toHaveValue('é'.repeat(1500));
});

test('long unbroken values wrap and the export menu returns focus', async ({ page }) => {
  await open(page);
  await page.getByRole('button', { name: 'Sources' }).click();
  await page.getByRole('textbox', { name: 'Solicitation text' }).fill(`# ${'T'.repeat(90)}\n## 1 ${'S'.repeat(90)}\nThe vendor shall migrate ${'records'.repeat(30)}.`);
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.locator('[data-key="sources"]')).toBeFocused();
  const overflow = () => page.evaluate(() => Math.max(...[document.documentElement, ...document.querySelectorAll('nav, main, aside')]
    .map((n) => n.scrollWidth - n.clientWidth)));
  for (const name of ['Contents', 'Outline', 'Evidence'] as const) {
    await pane(page, name);
    expect(await overflow(), name).toBeLessThanOrEqual(0);
  }
  const summary = page.locator('summary', { hasText: 'Export' });
  await summary.click();
  await page.keyboard.press('Escape');
  await expect(page.locator('details.menu[open]')).toHaveCount(0);
  await expect(summary).toBeFocused();
});

test('verdict labels stay on one line', async ({ page }) => {
  await open(page);
  await pane(page, 'Evidence');
  const heights = await page.locator('.verdicts button').evaluateAll((nodes) => nodes.map((n) => {
    const range = document.createRange();
    range.selectNodeContents(n.firstChild!);
    return range.getClientRects().length;
  }));
  expect(heights).toEqual([1, 1, 1]);
});

test('when the copy aside fails, the unreadable original is not overwritten', async ({ page }) => {
  await open(page);
  await page.addInitScript(() => {
    const set = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key: string, value: string) {
      if (key.endsWith('.unreadable')) throw new DOMException('full', 'QuotaExceededError');
      set.call(this, key, value);
    };
  });
  await page.evaluate(() => localStorage.setItem('settlebrief.v1', 'U0JSRjFnYXJiYWdl'));
  await page.reload();
  await expect(page.locator('.alert')).toContainText('Autosave is off');
  await pane(page, 'Evidence');
  await page.locator('[data-key="v-supports"]').click();
  expect(await page.evaluate(() => localStorage.getItem('settlebrief.v1'))).toBe('U0JSRjFnYXJiYWdl');
});

test('a second tab adopts what the first one saved', async ({ page, context }) => {
  await open(page);
  const other = await context.newPage();
  await other.goto('./');
  await expect(other.getByRole('heading', { level: 1 })).toBeVisible();
  await pane(page, 'Evidence');
  await page.locator('[data-key="v-supports"]').click();
  await expect(other.locator('.progress')).toHaveText((await progress(page).textContent())!);
  await expect(other.locator('.alert')).toContainText('another tab');
  await other.close();
});
