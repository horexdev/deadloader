// The mock app in a real browser without a window, for what only a real layout can answer (tests run in happy-dom,
// which has none). It drives the Edge or Chrome of the machine over the DevTools protocol: no dependency for it.

import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { createServer } from 'vite';
import { mockPictures } from './mock-pictures.ts';

const root = fileURLToPath(new URL('..', import.meta.url));

/** An installed Chromium browser: `BROWSER_PATH`, else Edge or Chrome where they usually are. */
export function browserPath(): string | undefined {
  const places = [
    process.env.BROWSER_PATH,
    String.raw`C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe`,
    String.raw`C:\Program Files\Microsoft\Edge\Application\msedge.exe`,
    String.raw`C:\Program Files\Google\Chrome\Application\chrome.exe`,
    '/usr/bin/google-chrome',
    '/usr/bin/microsoft-edge',
    '/usr/bin/chromium',
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  ];
  return places.find((place) => place !== undefined && place !== '' && existsSync(place));
}

export interface Page {
  /** Opens `address` (`?scenario=…#/library`) in a window of this size, from a fresh start, once `ready` is on it. */
  open(address: string, size: { width: number; height: number }, ready: string): Promise<void>;
  /** Runs an expression in the page and returns its value. */
  run<T>(expression: string): Promise<T>;
  /** Waits until the expression is true. */
  until(expression: string): Promise<void>;
  /** A PNG of the page. */
  picture(): Promise<Uint8Array>;
  close(): Promise<void>;
}

interface Reply {
  id?: number;
  result?: Record<string, unknown>;
  error?: { message: string };
}

export async function openBrowser(path: string): Promise<Page> {
  const server = await createServer({
    root,
    configFile: false,
    mode: 'mock',
    logLevel: 'error',
    // Its own cache: `pnpm dev:mock` may be running from the same folder.
    cacheDir: 'node_modules/.vite-layout',
    plugins: [svelte(), mockPictures()],
    resolve: { alias: { '@tauri-apps/api/core': join(root, 'src/mock/core.ts') }, conditions: ['browser', 'module', 'development'] },
    optimizeDeps: { entries: ['index.html', 'src/screens/*/Screen.svelte', 'src/wizard/Wizard.svelte'] },
    server: { host: '127.0.0.1', port: 0, hmr: false, watch: null },
  });
  await server.listen();
  const origin = server.resolvedUrls?.local[0] ?? '';

  const profile = mkdtempSync(join(tmpdir(), 'deadloader-layout-'));
  const browser = spawn(path, [
    '--headless=new',
    '--remote-debugging-port=0',
    `--user-data-dir=${profile}`,
    '--no-first-run',
    '--disable-extensions',
    '--force-prefers-reduced-motion',
    // The same on every machine, in the language with the longest words.
    '--accept-lang=de',
    // The runners' container has no user namespaces for the sandbox; only our own page is opened.
    ...(process.env.CI ? ['--no-sandbox'] : []),
    'about:blank',
  ]);
  const devtools = await new Promise<string>((resolve, reject) => {
    let said = '';
    browser.stderr.on('data', (chunk: unknown) => {
      said += String(chunk);
      const address = /ws:\/\/\S+/.exec(said)?.[0];
      if (address) {
        resolve(address);
      }
    });
    browser.once('error', reject);
    browser.once('exit', (code) => reject(new Error(`the browser ended with ${code}: ${said}`)));
  });

  const targets = (await (await fetch(`http://${new URL(devtools).host}/json/list`)).json()) as {
    type: string;
    webSocketDebuggerUrl: string;
  }[];
  const tab = targets.find((target) => target.type === 'page');
  if (!tab) {
    throw new Error('the browser has no page');
  }
  const socket = new WebSocket(tab.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve, { once: true });
    socket.addEventListener('error', reject, { once: true });
  });

  let last = 0;
  const waiting = new Map<number, (reply: Reply) => void>();
  socket.addEventListener('message', (event) => {
    const reply = JSON.parse(String(event.data)) as Reply;
    if (reply.id !== undefined) {
      waiting.get(reply.id)?.(reply);
      waiting.delete(reply.id);
    }
  });
  async function send(method: string, params: Record<string, unknown> = {}): Promise<Record<string, unknown>> {
    last += 1;
    const id = last;
    const answer = new Promise<Reply>((resolve) => waiting.set(id, resolve));
    socket.send(JSON.stringify({ id, method, params }));
    const reply = await answer;
    if (reply.error) {
      throw new Error(`${method}: ${reply.error.message}`);
    }
    return reply.result ?? {};
  }

  async function run<T>(expression: string): Promise<T> {
    const reply = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    const failed = reply.exceptionDetails as { exception?: { description?: string }; text: string } | undefined;
    if (failed) {
      throw new Error(failed.exception?.description ?? failed.text);
    }
    return (reply.result as { value: T }).value;
  }

  async function until(expression: string): Promise<void> {
    const end = Date.now() + 30_000;
    while (!(await run<boolean>(`Boolean(${expression})`).catch(() => false))) {
      if (Date.now() > end) {
        throw new Error(`still not true: ${expression}`);
      }
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
  }

  return {
    run,
    until,
    async open(address, size, ready) {
      await send('Emulation.setDeviceMetricsOverride', { ...size, deviceScaleFactor: 1, mobile: false });
      // By way of an empty page: a new hash alone would not load the app again.
      await send('Page.navigate', { url: 'about:blank' });
      await until(`location.href === 'about:blank'`);
      await send('Page.navigate', { url: `${origin}${address}` });
      await until(ready);
      // A font that arrives later wraps lines anew and moves what is under them.
      await run('Promise.all([...document.fonts].map((font) => font.load())).then(() => true)');
    },
    async picture() {
      const { data } = await send('Page.captureScreenshot', { format: 'png' });
      return Uint8Array.from(atob(String(data)), (c) => c.charCodeAt(0));
    },
    async close() {
      const ended = new Promise((resolve) => browser.once('exit', resolve));
      browser.removeAllListeners('exit');
      browser.once('exit', () => undefined);
      await send('Browser.close').catch(() => undefined);
      socket.close();
      await Promise.race([ended, new Promise((resolve) => setTimeout(resolve, 5_000))]);
      browser.kill();
      await server.close();
      try {
        rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
      } catch {
        // The browser may still hold a file; the folder is in the system's temporary files.
      }
    },
  };
}
