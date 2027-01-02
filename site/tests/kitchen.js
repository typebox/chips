// Tests what the browser remembers about the kitchen, on the real pages: node site/tests/kitchen.js
// Make the site first. This needs Chrome or Chromium, and nothing else. `CHROME` can say where it is.
const http = require('node:http'), fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const { spawn } = require('node:child_process');
const site = path.join(__dirname, '../../target/site');
const day = n => `/days/${fs.readdirSync(path.join(site, 'days')).find(d => d.startsWith(n))}/index.html`;

// This function runs in the browser. Each page is in a frame, and two frames are like two tabs.
const inBrowser = async (day3, day5) => {
  const is = (a, b, why) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(`${why}: ${JSON.stringify(a)}, and not ${JSON.stringify(b)}`); };
  const open = async url => {
    const frame = document.createElement('iframe'); frame.width = 1000; frame.height = 800; frame.src = url;
    await new Promise(done => { frame.onload = done; document.body.append(frame); });
    return frame;
  };
  const again = frame => new Promise(done => { frame.onload = done; frame.contentWindow.location.reload(); });
  const all = (f, q) => [...f.contentDocument.querySelectorAll(q)], one = (f, q) => f.contentDocument.querySelector(q);
  const press = (f, step) => one(f, `[data-step=${step}] > summary`).click();
  const steps = f => all(f, '[data-step]').filter(d => d.open).map(d => d.dataset.step);
  const kept = () => JSON.parse(localStorage.getItem('chips-kitchen'));
  const marked = f => !one(f, '.briefing .peeked').hidden;
  const row = (f, n) => one(f, `.full [data-day="${n}"]`);
  // A browser tells a page about a change a moment later. So wait for what must come, and wait a fixed
  // time before you say that something did not come.
  const until = async (test, why) => { for (let i = 0; i < 200; i++) { if (test()) return; await new Promise(r => setTimeout(r, 20)); } throw new Error(`it never came: ${why}`); };
  const quiet = () => new Promise(r => setTimeout(r, 150));
  const fresh = () => { document.body.replaceChildren(); localStorage.clear(); };
  const tests = {
    async 'the first visit has all closed, and keeps nothing'() {
      const f = await open(day3); await quiet();
      is([steps(f), marked(f), localStorage.length], [[], false, 0], 'the first visit');
    },
    async 'what is open stays open, and it solves and opens no day'() {
      const f = await open(day3); press(f, 'kitchen'); press(f, 'nudge');
      await until(() => kept()?.[3]?.length === 2, 'the two open parts');
      is([marked(f), Object.keys(localStorage)], [true, ['chips-kitchen']], 'after two parts');
      await again(f); await quiet();
      is([steps(f), marked(f)], [['kitchen', 'nudge'], true], 'after a reload');
      is([one(f, '.lock').hidden, one(f, '.briefing .state').textContent], [false, 'locked'], 'the lock');
      is(steps(await open(day5)), [], 'another day');
    },
    async 'a closed part keeps the mark'() {
      const f = await open(day3); press(f, 'kitchen'); await until(() => kept()?.[3], 'the day');
      press(f, 'kitchen'); await until(() => kept()[3].length === 0, 'the closed part');
      await again(f); await quiet(); is([steps(f), marked(f)], [[], true], 'after a reload');
    },
    async '"Clear this mark" holds in another tab too'() {
      const a = await open(day3); press(a, 'kitchen'); await until(() => kept()?.[3], 'the day');
      const b = await open(day3); await quiet(); is([steps(b), marked(b)], [['kitchen'], true], 'the second tab');
      one(a, '.clear').click(); await until(() => !marked(b), 'the second tab loses the mark');
      await quiet(); is([steps(a), marked(a), kept()], [[], false, {}], 'the first tab');
      press(b, 'kitchen'); await quiet(); is([kept(), marked(b)], [{}, false], 'to close a part in the second tab');
    },
    async 'the home page shows the marks and clears them'() {
      localStorage.setItem('chips-kitchen', '{"3":["kitchen"],"5":[]}');
      const f = await open('/index.html'), label = n => row(f, n).querySelector('a').getAttribute('aria-label');
      is([3, 4, 5].map(n => !!row(f, n).querySelector('.peeked')), [true, false, true], 'the marks');
      is([label(3).endsWith('locked (peeked)'), label(4).endsWith('locked')], [true, true], 'the names of the rows');
      is([one(f, '.peeks').hidden, !!one(f, '.now .peeked')], [false, false], 'the button, and the short board');
      one(f, '.peeks button').click(); await quiet();
      is([all(f, '.full .peeked').length, one(f, '.peeks').hidden, kept()], [0, true, {}], 'after the button');
    },
    async 'a link with ?fork= reads no mark of yours, and keeps none'() {
      localStorage.setItem('chips-kitchen', '{"3":["kitchen"]}');
      const f = await open(`${day3}?fork=ana`); await quiet(); is([steps(f), marked(f)], [[], false], 'the page of a guest');
      press(f, 'kitchen'); press(f, 'nudge'); await quiet();
      is([steps(f), marked(f), kept()], [['kitchen', 'nudge'], false, { 3: ['kitchen'] }], 'a guest opens two parts');
      const home = await open('/index.html?fork=ana'); is(all(home, '.full .peeked').length, 0, 'the home page of a guest');
    },
    async 'a broken list does no harm'() {
      for (const text of ['{', 'null', '7', '{"3":5}']) {
        localStorage.setItem('chips-kitchen', text); const f = await open(day3); await quiet(); is(steps(f), [], text);
        press(f, 'kitchen'); await until(() => { try { return kept()?.[3]?.length === 1; } catch { return false; } }, `a new list after ${text}`);
      }
    },
  };
  const failed = [];
  for (const [name, test] of Object.entries(tests)) { fresh(); try { await test(); } catch (e) { failed.push(`${name}\n  ${e.message}`); } }
  await fetch('/result', { method: 'POST', body: JSON.stringify({ count: Object.keys(tests).length, failed }) });
};

const names = process.platform === 'win32'
  ? [process.env.PROGRAMFILES, process.env['PROGRAMFILES(X86)']].filter(Boolean).map(f => path.join(f, 'Google/Chrome/Application/chrome.exe'))
  : ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ...(process.env.PATH ?? '').split(':').flatMap(f => ['google-chrome', 'chromium', 'chromium-browser'].map(n => path.join(f, n)))];
const chrome = process.env.CHROME || names.find(f => fs.existsSync(f));
const stop = message => { console.error(`kitchen.js: ${message}`); process.exit(1); };
if (!chrome) stop('there is no Chrome here. Write where it is in CHROME.');
if (!fs.existsSync(path.join(site, 'index.html'))) stop('make the site first: cargo run --manifest-path site/Cargo.toml');

const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css' };
const server = http.createServer((ask, answer) => {
  const { pathname } = new URL(ask.url, 'http://localhost'), file = path.join(site, pathname);
  if (pathname === '/test') return answer.setHeader('content-type', types['.html']).end(`<!doctype html><title>test</title><body><script>(${inBrowser})(${JSON.stringify(day('03'))}, ${JSON.stringify(day('05'))})</script>`);
  if (pathname === '/result') {
    let text = ''; ask.on('data', d => { text += d; }); ask.on('end', () => { answer.end(); finish(JSON.parse(text)); });
    return;
  }
  if (!file.startsWith(site + path.sep) || !fs.existsSync(file)) { answer.statusCode = 404; return answer.end(); }
  answer.setHeader('content-type', types[path.extname(file)] ?? 'application/octet-stream'); fs.createReadStream(file).pipe(answer);
});
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'chips-kitchen-'));
let browser;
const finish = ({ count, failed, message }) => {
  clearTimeout(late); server.close(); server.closeAllConnections();
  // The helpers of the browser write to its folder for a moment longer. A folder that stays is no error.
  browser.removeAllListeners('exit'); browser.on('exit', () => fs.rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }, () => {
    if (message || failed.length) stop(message ?? failed.join('\n'));
    console.log(`kitchen.js: all good, ${count} tests`);
  }));
  if (browser.exitCode === null && browser.signalCode === null) browser.kill(); else browser.emit('exit');
};
const late = setTimeout(() => finish({ message: 'the browser gave no answer in 60 seconds' }), 60000);
server.listen(0, '127.0.0.1', () => {
  // The page of a guest asks GitHub. Here it finds no network, so a test depends on nobody else.
  browser = spawn(chrome, ['--headless', '--no-first-run', '--disable-gpu', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', `--user-data-dir=${profile}`,
    ...(process.getuid?.() === 0 ? ['--no-sandbox'] : []), `http://127.0.0.1:${server.address().port}/test`], { stdio: 'ignore' });
  browser.on('error', e => { fs.rmSync(profile, { recursive: true, force: true }); stop(`${chrome}: ${e.message}`); });
  browser.on('exit', code => finish({ message: `the browser stopped with ${code}` }));
});
