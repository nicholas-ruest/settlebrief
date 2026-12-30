import { defineConfig, devices } from '@playwright/test';

// BASE_URL points the same journeys at the public demo.
const external = process.env.BASE_URL;

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  reporter: [['list']],
  use: { baseURL: external ?? 'http://127.0.0.1:4466/' },
  webServer: external ? undefined : { command: 'npx vite preview --host 127.0.0.1 --port 4466 --strictPort', url: 'http://127.0.0.1:4466/', reuseExistingServer: false },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 } } },
    { name: 'mobile', use: { ...devices['Pixel 7'] } },
  ],
});
