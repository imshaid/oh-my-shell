// Drives every page of the built site in headless Chrome and reports what a person would see go
// wrong: console messages, requests to another host, a page wider than the window, terminals whose
// final text changes after a replay, copy buttons that copy the wrong text, the keyboard shortcuts,
// the menu on a phone. It also writes screenshots for a look by eye.
//
// Usage (Node 22 or newer, no packages; serve docs/ first, for example with
// `python3 -m http.server -d docs 8765 --bind 127.0.0.1`):
//   node site/tools/verify-pages.mjs http://127.0.0.1:8765 OUT_DIR [page.html ...]
// Exit status 1 when a check fails. Chrome comes from $CHROME or `google-chrome-stable`.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const [base, out, ...only] = process.argv.slice(2);
if (!base || !out) {
  console.error('usage: verify-pages.mjs BASE_URL OUT_DIR [page.html ...]');
  process.exit(2);
}
const origin = new URL(base).origin;
const docs = path.join(path.dirname(new URL(import.meta.url).pathname), '..', '..', 'docs');
const pages = only.length ? only : fs.readdirSync(docs).filter((f) => f.endsWith('.html')).sort();
fs.mkdirSync(out, { recursive: true });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const problems = [];
function problem(where, what) { problems.push(`${where}: ${what}`); console.log(`  FAIL ${where}: ${what}`); }

// ---- Chrome and the DevTools protocol ----
const profile = fs.mkdtempSync(path.join(out, 'profile-'));
const chrome = spawn(process.env.CHROME || 'google-chrome-stable', [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run',
  '--no-default-browser-check', '--disable-extensions', '--disable-background-networking',
  '--disable-component-update', '--disable-sync', '--no-pings', '--hide-scrollbars', 'about:blank',
], { stdio: 'ignore' });
let wsUrl = null;
for (let i = 0; i < 100 && !wsUrl; i++) {
  await sleep(100);
  try {
    const [port, p] = fs.readFileSync(path.join(profile, 'DevToolsActivePort'), 'utf8').trim().split('\n');
    wsUrl = `ws://127.0.0.1:${port}${p}`;
  } catch { /* not yet */ }
}
if (!wsUrl) { chrome.kill('SIGKILL'); throw new Error('Chrome did not start'); }

const ws = new WebSocket(wsUrl);
await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
let nextId = 0;
const pending = new Map();
const listeners = new Set();
ws.onmessage = (m) => {
  const msg = JSON.parse(m.data);
  if (msg.id && pending.has(msg.id)) {
    const { res, rej, method } = pending.get(msg.id);
    pending.delete(msg.id);
    if (msg.error) rej(new Error(`${method}: ${msg.error.message}`)); else res(msg.result);
  } else for (const l of listeners) l(msg);
};
function send(method, params = {}, sessionId) {
  const id = ++nextId;
  ws.send(JSON.stringify({ id, method, params, sessionId }));
  return new Promise((res, rej) => pending.set(id, { res, rej, method }));
}

async function openTab({ width, height, mobile = false, dark = false, reduced = false, js = true, init = '' }) {
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
  const s = (m, p) => send(m, p, sessionId);
  const log = { messages: [], requests: [] };
  const waiters = [];
  const listener = (msg) => {
    if (msg.sessionId !== sessionId) return;
    const p = msg.params;
    if (msg.method === 'Runtime.consoleAPICalled') log.messages.push(`console.${p.type}: ${p.args.map((a) => a.value ?? a.description ?? '').join(' ')}`);
    else if (msg.method === 'Runtime.exceptionThrown') log.messages.push(`exception: ${p.exceptionDetails.exception?.description ?? p.exceptionDetails.text}`);
    else if (msg.method === 'Log.entryAdded') log.messages.push(`log.${p.entry.level}: ${p.entry.text} ${p.entry.url ?? ''}`);
    else if (msg.method === 'Network.requestWillBeSent') log.requests.push(p.request.url);
    else if (msg.method === 'Network.loadingFailed' && !p.canceled) log.messages.push(`network failed: ${p.errorText}`);
    else if (msg.method === 'Network.responseReceived' && p.response.status >= 400) log.messages.push(`HTTP ${p.response.status}: ${p.response.url}`);
    for (const w of waiters.splice(0)) if (w.method === msg.method) w.res(); else waiters.push(w);
  };
  listeners.add(listener);
  await s('Page.enable'); await s('Runtime.enable'); await s('Log.enable'); await s('Network.enable');
  await s('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile });
  if (mobile) await s('Emulation.setTouchEmulationEnabled', { enabled: true });
  await s('Emulation.setEmulatedMedia', { features: [
    { name: 'prefers-color-scheme', value: dark ? 'dark' : 'light' },
    { name: 'prefers-reduced-motion', value: reduced ? 'reduce' : 'no-preference' },
  ] });
  if (!js) await s('Emulation.setScriptExecutionDisabled', { value: true });
  if (init) await s('Page.addScriptToEvaluateOnNewDocument', { source: init });
  await s('Emulation.setFocusEmulationEnabled', { enabled: true });
  const tab = {
    s, log,
    event(method) { return new Promise((res) => waiters.push({ method, res })); },
    async go(url) {
      const loaded = tab.event('Page.loadEventFired');
      await s('Page.navigate', { url });
      await loaded;
      await tab.ev('document.fonts ? document.fonts.ready.then(() => true) : true');
      // The cover's words rise and fade in for about 1.9 s (CSS, so also without JavaScript).
      await sleep(url.endsWith('/index.html') ? 2500 : 250);
    },
    async ev(expression) {
      const r = await s('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true, userGesture: true });
      if (r.exceptionDetails) throw new Error(`${expression.slice(0, 80)}: ${r.exceptionDetails.exception?.description ?? r.exceptionDetails.text}`);
      return r.result.value;
    },
    async key(key, code, text) {
      await s('Input.dispatchKeyEvent', { type: 'keyDown', key, code, text });
      await s('Input.dispatchKeyEvent', { type: 'keyUp', key, code });
      await sleep(120);
    },
    async shot(file, full = true) {
      const m = await s('Page.getLayoutMetrics');
      const h = Math.min(Math.ceil(m.cssContentSize.height), 16000);
      const w = Math.ceil(m.cssLayoutViewport.clientWidth);
      const r = await s('Page.captureScreenshot', full
        ? { format: 'png', captureBeyondViewport: true, clip: { x: 0, y: 0, width: w, height: h, scale: 1 } }
        : { format: 'png' });
      fs.writeFileSync(path.join(out, file), Buffer.from(r.data, 'base64'));
    },
    async close() { listeners.delete(listener); await send('Target.closeTarget', { targetId }); },
  };
  return tab;
}

// ---- checks shared by every mode ----
function checkLog(where, tab) {
  for (const m of tab.log.messages) problem(where, m);
  for (const u of tab.log.requests) {
    if (!(u.startsWith(origin + '/') || u.startsWith('data:'))) problem(where, `request to another place: ${u}`);
  }
  tab.log.messages.length = 0;
  tab.log.requests.length = 0;
}
const OVERFLOW = `(() => {
  const W = document.documentElement.clientWidth, bad = [];
  const clipped = (el) => { for (let a = el.parentElement; a; a = a.parentElement) {
    const o = getComputedStyle(a).overflowX; if (o !== 'visible') return true; } return false; };
  for (const el of document.querySelectorAll('body *')) {
    const r = el.getBoundingClientRect();
    if (!r.width || r.right <= W + 1 || clipped(el)) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.display === 'none') continue;
    bad.push(el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + (typeof el.className === 'string' && el.className ? '.' + el.className.trim().split(/\\s+/).join('.') : '') + ' right=' + Math.round(r.right));
  }
  return { W, sw: document.documentElement.scrollWidth, bad };
})()`;
async function checkWidth(where, tab) {
  const o = await tab.ev(OVERFLOW);
  if (o.sw > o.W + 1) problem(where, `page is ${o.sw}px wide in a ${o.W}px window`);
  for (const b of o.bad.slice(0, 8)) problem(where, `sticks out of the window: ${b}`);
}
const ROWS_VISIBLE = `[...document.querySelectorAll('figure.term .tbody .r')].filter((r) => getComputedStyle(r).visibility !== 'visible').length`;
const TERM_HTML = `[...document.querySelectorAll('figure.term .tbody')].map((b) => b.innerHTML)`;
const norm = (h) => h.replace(/ class="r( t)? ?pending"/g, ' class="r$1"').replace(/class="r t pending"/g, 'class="r t"');

const summary = {};
const slug = (p) => p.replace(/\.html$/, '');

// ---- 1. no JavaScript: the static page, and the reference text of every terminal ----
console.log('mode: no JavaScript, light, 1280');
const staticTerms = {};
{
  const tab = await openTab({ width: 1280, height: 900, js: false });
  for (const p of pages) {
    const where = `nojs ${p}`;
    await tab.go(`${base}/${p}`);
    staticTerms[p] = await tab.ev(TERM_HTML);
    const hiddenRows = await tab.ev(ROWS_VISIBLE);
    if (hiddenRows) problem(where, `${hiddenRows} terminal rows are hidden without JavaScript`);
    const shown = await tab.ev(`[...document.querySelectorAll('#nav-toggle,#search-open,#theme-toggle,#copy')].filter((b) => getComputedStyle(b).display !== 'none').map((b) => b.id)`);
    if (shown.length) problem(where, `buttons that need JavaScript are shown: ${shown.join(', ')}`);
    await checkWidth(where, tab);
    await tab.shot(`nojs-${slug(p)}.png`);
    checkLog(where, tab);
  }
  await tab.close();
}

// ---- 2. light, 1280, animations on: terminals replay, copy, shortcuts ----
console.log('mode: light, 1280, animations on');
{
  const tab = await openTab({ width: 1280, height: 900, init: "try { localStorage.setItem('omsh-speed', '4') } catch (e) {}" });
  await send('Browser.grantPermissions', { origin, permissions: ['clipboardReadWrite', 'clipboardSanitizedWrite'] });
  for (const p of pages) {
    const where = `light ${p}`;
    await tab.go(`${base}/${p}`);
    await tab.s('Page.bringToFront');
    await checkWidth(where, tab);
    await tab.shot(`light-${slug(p)}.png`, false);
    // Links to other sites open in a new tab, safely; links inside the site stay in the same tab.
    const badLinks = await tab.ev(`[...document.querySelectorAll('a[href]')].filter((a) => { const out = a.getAttribute('href').startsWith('https://'); return out ? (a.target !== '_blank' || a.rel !== 'noopener noreferrer') : a.hasAttribute('target'); }).map((a) => a.getAttribute('href'))`);
    for (const h of badLinks) problem(where, `link ${h} has the wrong target or rel`);
    const n = await tab.ev(`document.querySelectorAll('figure.term').length`);
    // The first terminal in view starts by itself.
    if (n) {
      const auto = await tab.ev(`(() => { const f = [...document.querySelectorAll('figure.term')].find((f) => { const r = f.getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight; }); return f ? (f.classList.contains('playing') || [...f.querySelectorAll('.r')].every((r) => !r.classList.contains('pending')) ? 'started' : 'waiting') : 'none in view'; })()`);
      if (auto === 'waiting') problem(where, 'the terminal in view did not start by itself');
    }
    for (let i = 0; i < n; i++) {
      // A quiet terminal on the cover: no controls, no caption, no size; it plays by itself, again and again.
      if (await tab.ev(`document.querySelectorAll('figure.term')[${i}].classList.contains('loop')`)) {
        const extras = await tab.ev(`document.querySelectorAll('figure.term')[${i}].querySelectorAll('.tctl, figcaption, .tsize').length`);
        if (extras) problem(where, `the looping terminal has ${extras} controls, captions or sizes`);
        let starts = 0, was = false, idleHtml = null;
        for (let t = 0; t < 150 && starts < 3; t++) {
          const now = await tab.ev(`document.querySelectorAll('figure.term')[${i}].classList.contains('playing')`);
          if (now && !was) starts += 1;
          if (!now && starts) idleHtml = (await tab.ev(TERM_HTML))[i];
          was = now;
          await sleep(200);
        }
        if (starts < 2) problem(where, `the looping terminal started ${starts} time(s) in 30 s, it should play again and again`);
        if (idleHtml !== null && norm(idleHtml) !== norm(staticTerms[p][i])) problem(where, 'the looping terminal ends on a different screen than the page without JavaScript');
        continue;
      }
      await tab.ev(`(() => { const f = document.querySelectorAll('figure.term')[${i}]; f.scrollIntoView({ block: 'center' }); [...f.querySelectorAll('.tctl button')].find((b) => b.textContent === 'Replay').click(); })()`);
      const sawPlaying = await tab.ev(`document.querySelectorAll('figure.term')[${i}].classList.contains('playing')`);
      if (!sawPlaying) problem(where, `terminal ${i + 1} did not start on Replay`);
      let done = false;
      for (let t = 0; t < 600 && !done; t++) {
        await sleep(100);
        done = await tab.ev(`!document.querySelectorAll('figure.term')[${i}].classList.contains('playing')`);
      }
      if (!done) { problem(where, `terminal ${i + 1} still playing after 60 s`); continue; }
      const after = (await tab.ev(TERM_HTML))[i];
      if (norm(after) !== norm(staticTerms[p][i])) {
        problem(where, `terminal ${i + 1}: the text after the replay differs from the page without JavaScript`);
        fs.writeFileSync(path.join(out, `diff-${slug(p)}-${i + 1}.txt`), `STATIC\n${staticTerms[p][i]}\n\nAFTER\n${after}\n`);
      }
      const copy = await tab.ev(`(() => { const f = document.querySelectorAll('figure.term')[${i}]; const b = [...f.querySelectorAll('.tctl button')].find((b) => b.textContent === 'Copy'); if (!b) return null; b.click(); return f.dataset.cmds; })()`);
      if (copy !== null) {
        await sleep(150);
        const got = await tab.ev('navigator.clipboard.readText()');
        if (got !== copy) problem(where, `terminal ${i + 1}: Copy gave ${JSON.stringify(got)}, expected ${JSON.stringify(copy)}`);
        const typed = await tab.ev(`[...document.querySelectorAll('figure.term')[${i}].querySelectorAll('.r.t .y')].map((y) => y.textContent.trim()).filter(Boolean).join('\\n')`);
        if (typed !== copy) problem(where, `terminal ${i + 1}: Copy text ${JSON.stringify(copy)} is not the typed text ${JSON.stringify(typed)}`);
      }
    }
    const codes = await tab.ev(`document.querySelectorAll('pre.code').length`);
    for (let i = 0; i < codes; i++) {
      const want = await tab.ev(`(() => { const pre = document.querySelectorAll('pre.code')[${i}]; const c = pre.cloneNode(true); c.querySelectorAll('button').forEach((b) => b.remove()); pre.parentElement.querySelector('button.copy-code').click(); return c.textContent.replace(/\\n$/, ''); })()`);
      await sleep(150);
      const got = await tab.ev('navigator.clipboard.readText()');
      if (got !== want) problem(where, `code block ${i + 1}: Copy gave ${JSON.stringify(got)}, expected ${JSON.stringify(want)}`);
    }
    if (p === 'index.html') {
      await tab.ev(`document.getElementById('copy').click()`);
      await sleep(150);
      const got = await tab.ev('navigator.clipboard.readText()');
      const want = await tab.ev(`document.getElementById('cmd').childNodes[0].nodeValue`);
      if (got !== want) problem(where, `install Copy gave ${JSON.stringify(got)}, expected ${JSON.stringify(want)}`);
    }
    summary[p] = { terminals: n, codeBlocks: codes };
    checkLog(where, tab);
  }

  // Shortcuts, search and the theme button, on one page with headings and a terminal.
  const where = 'shortcuts risk-levels.html';
  await tab.go(`${base}/risk-levels.html`);
  await tab.ev(`localStorage.removeItem('omsh-theme')`);
  await tab.key('/', 'Slash', '/');
  if (!(await tab.ev(`!!document.querySelector('.dialog .search-input')`))) problem(where, '/ did not open search');
  await tab.s('Input.insertText', { text: 'trash' });
  await sleep(400);
  const hits = await tab.ev(`document.querySelectorAll('.results a').length`);
  if (!hits) problem(where, 'search for "trash" found nothing');
  const first = await tab.ev(`(document.querySelector('.results a') || {}).getAttribute ? document.querySelector('.results a').getAttribute('href') : null`);
  await tab.shot('search.png', false);
  await tab.key('Escape', 'Escape');
  if (await tab.ev(`!!document.querySelector('.overlay')`)) problem(where, 'Esc did not close search');
  await tab.key('k', 'KeyK');
  await tab.s('Input.dispatchKeyEvent', { type: 'keyDown', key: 'k', code: 'KeyK', modifiers: 2 });
  await tab.s('Input.dispatchKeyEvent', { type: 'keyUp', key: 'k', code: 'KeyK', modifiers: 2 });
  await sleep(150);
  if (!(await tab.ev(`!!document.querySelector('.dialog .search-input')`))) problem(where, 'Ctrl+K did not open search');
  await tab.key('Escape', 'Escape');
  await tab.key('?', 'Slash', '?');
  if (!(await tab.ev(`!!document.querySelector('.dialog dl.keys')`))) problem(where, '? did not open the shortcut list');
  const keys = await tab.ev(`[...document.querySelectorAll('.dialog dl.keys dt')].map((dt) => [...dt.childNodes].map((n) => n.nodeName === 'KBD' ? '[' + n.textContent + ']' : n.textContent.trim()).join(' '))`);
  if (keys.join(' | ') !== '[/] or [Ctrl+K] | [?] | [t] | [j] / [k] | [r] | [Esc]') problem(where, `the shortcut keys read ${keys.join(' | ')}`);
  await tab.shot('shortcuts.png', false);
  await tab.key('Escape', 'Escape');
  const themes = [];
  for (let i = 0; i < 3; i++) {
    await tab.key('t', 'KeyT', 't');
    themes.push(`${await tab.ev(`document.documentElement.getAttribute('data-theme')`)}/${await tab.ev(`localStorage.getItem('omsh-theme')`)}/${await tab.ev(`document.getElementById('theme-toggle').getAttribute('aria-label')`)}`);
  }
  if (themes.join(' ') !== 'light/light/Theme: light. Switch to dark. dark/dark/Theme: dark. Switch to system. null/null/Theme: system. Switch to light.') problem(where, `t cycles ${themes.join(' ')}`);
  const y0 = await tab.ev('scrollY');
  await tab.key('j', 'KeyJ', 'j');
  await sleep(900);
  const y1 = await tab.ev('scrollY');
  if (!(y1 > y0)) problem(where, `j did not move down (${y0} to ${y1})`);
  await tab.key('k', 'KeyK', 'k');
  await sleep(900);
  if (!((await tab.ev('scrollY')) < y1)) problem(where, 'k did not move up');
  const stored = await tab.ev('Object.keys(localStorage).sort().join(",")');
  if (stored !== 'omsh-speed') problem(where, `localStorage holds ${stored}`);
  summary.shortcuts = { firstSearchHit: first, themes };
  checkLog(where, tab);
  await tab.close();
}

// ---- 3. dark (system), 1280, reduced motion: everything shown at once ----
console.log('mode: dark, 1280, reduced motion');
{
  const tab = await openTab({ width: 1280, height: 900, dark: true, reduced: true });
  for (const p of pages) {
    const where = `dark ${p}`;
    await tab.go(`${base}/${p}`);
    const hidden = await tab.ev(ROWS_VISIBLE);
    if (hidden) problem(where, `${hidden} terminal rows hidden with reduced motion`);
    const playing = await tab.ev(`document.querySelectorAll('figure.term.playing').length`);
    if (playing) problem(where, 'a terminal plays with reduced motion');
    const now = await tab.ev(TERM_HTML);
    now.forEach((h, i) => { if (norm(h) !== norm(staticTerms[p][i])) problem(where, `terminal ${i + 1} differs from the page without JavaScript`); });
    const label = await tab.ev(`(document.querySelector('#prefs button:nth-of-type(2)') || {}).textContent || ''`);
    if (label && label !== 'Animations: off (system)') problem(where, `animations button says ${label}`);
    await checkWidth(where, tab);
    await tab.shot(`dark-${slug(p)}.png`);
    checkLog(where, tab);
  }
  await tab.close();
}

// ---- 4. phone width, light and dark ----
for (const dark of [false, true]) {
  const name = dark ? 'phone-dark' : 'phone-light';
  console.log(`mode: ${name}, 390 x 844`);
  const tab = await openTab({ width: 390, height: 844, mobile: true, dark, reduced: true });
  for (const p of pages) {
    const where = `${name} ${p}`;
    await tab.go(`${base}/${p}`);
    await checkWidth(where, tab);
    await tab.shot(`${name}-${slug(p)}.png`);
    if (p !== 'index.html' && !dark) {
      const before = await tab.ev(`document.getElementById('sidebar').getBoundingClientRect().right`);
      if (before > 1) problem(where, 'the menu is in view before it is opened');
      await tab.ev(`document.getElementById('nav-toggle').click()`);
      await sleep(400);
      const r = await tab.ev(`(() => { const r = document.getElementById('sidebar').getBoundingClientRect(); return { left: r.left, right: r.right, open: document.body.classList.contains('nav-open') }; })()`);
      if (!r.open || r.left < -1 || r.right < 200) problem(where, `the menu did not open: ${JSON.stringify(r)}`);
      if (p === 'quick-start.html') await tab.shot('phone-menu.png', false);
      await tab.key('Escape', 'Escape');
      if (await tab.ev(`document.body.classList.contains('nav-open')`)) problem(where, 'Esc did not close the menu');
    }
    checkLog(where, tab);
  }
  await tab.close();
}

ws.close();
chrome.kill('SIGTERM');
await sleep(300);
fs.rmSync(profile, { recursive: true, force: true });
fs.writeFileSync(path.join(out, 'summary.json'), JSON.stringify({ pages: pages.length, problems, summary }, null, 1));
console.log(`\n${pages.length} pages, ${problems.length} problems`);
process.exit(problems.length ? 1 : 0);
