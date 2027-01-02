// The list of solved missions, the locks, the form for your fork and the terminal. Each page can be
// read without this file. The pipeline of your fork says what is solved. When you choose to play without a
// fork, you mark a mission yourself, and the marks stay in this browser.
{
  const up = document.body.dataset.up, front = document.body.classList.contains('front');
  // These parts were on the front page before, and old links still go there.
  const MOVED = { '#play': 'how-to-play.html', '#in-your-fork': 'how-to-play.html', '#without-a-fork': 'how-to-play.html', '#new-days': 'how-to-play.html', '#who': 'docs/introduction.html' };
  const move = () => { if (front && Object.hasOwn(MOVED, location.hash)) location.replace(MOVED[location.hash] + location.search + location.hash); };
  move(); addEventListener('hashchange', move);
  // The two ways to play are on one page, and a person sees one of them.
  const tab = () => {
    if (!document.querySelector('.tabs')) return;
    if (location.hash === '#without-a-fork') document.body.classList.add('alone-tab');
    if (location.hash === '#in-your-fork') document.body.classList.remove('alone-tab');
    const second = document.body.classList.contains('alone-tab');
    document.querySelector('.tab-fork').ariaCurrent = second ? null : 'true'; document.querySelector('.tab-alone').ariaCurrent = second ? 'true' : null;
  };
  tab(); addEventListener('hashchange', tab);
  const KEY = 'chips-solved';
  const FORK = 'chips-fork';
  const ALONE = 'chips-alone';
  const kept = () => { try { return JSON.parse(localStorage.getItem(FORK)); } catch { return undefined; } };
  const keep = v => { try { v ? localStorage.setItem(FORK, JSON.stringify(v)) : localStorage.removeItem(FORK); } catch { /* private mode */ } };
  // A link with ?fork=name/chips-play shows the progress of that fork, and it does not change yours.
  const guest = Fork.name(new URLSearchParams(location.search).get('fork') || '');
  let state = guest ? { fork: guest, solved: [], notes: [] } : kept() ?? null;
  let solved = new Set();
  const load = () => { if (state) return new Set(state.solved); try { return new Set(JSON.parse(localStorage.getItem(KEY)) || []); } catch { return new Set(solved); } };
  const save = s => { try { localStorage.setItem(KEY, JSON.stringify([...s])); } catch { /* private mode: nothing is kept */ } };
  // Without a fork, a player must first say so. A mark from before that choice says so too.
  let chose = false;
  const alone = () => { if (state) return false; try { return chose || !!localStorage.getItem(ALONE) || load().size > 0; } catch { return chose; } };
  const goAlone = () => { try { localStorage.setItem(ALONE, 'yes'); } catch { chose = true; } };
  // A pipeline solves a mission. A player only marks it.
  const word = () => state ? 'solved' : 'marked';
  // Asks GitHub again when the last answer is older than a minute, or when you want it.
  const refresh = async (now, painted) => {
    if (!state || (!now && Date.now() - (state.at || 0) < 60000)) return painted();
    // The player can follow another fork while GitHub thinks. Then this answer is for nobody.
    const asked = state, same = () => state?.fork === asked.fork;
    try { const p = await Fork.progress(asked.fork, KNOWN, fetch.bind(window)); if (same()) state = { ...p, at: Date.now() }; }
    catch (e) { if (same()) state = { ...asked, notes: [e.message, 'This is the last answer that chips has.'], at: 0 }; }
    if (!guest && same() && kept()?.fork === state.fork) keep(state);
    solved = load(); painted();
  };
  solved = load();
  const where = () => {
    // The editor in the browser opens your fork. Without one, GitHub makes it at your first commit.
    document.querySelectorAll('.codespace').forEach(a => { a.href = `https://codespaces.new/${state && !guest ? state.fork : 'typebox/chips-play'}?quickstart=1`; });
  };
  // Another tab can change the list, and a step back can show a page from before a change.
  const watch = paint => {
    const again = () => { const now = kept(); if (!guest && now !== undefined) state = now; solved = load(); paint(); };
    addEventListener('storage', again);
    addEventListener('pageshow', e => { if (e.persisted) { again(); refresh(false, paint); } });
  };
  // A guest stays with the fork of the link, on each page of this site. A link to a part of this page stays as it is.
  const site = new URL(up || '.', location.href).href;
  if (guest) document.querySelectorAll('a[href]:not([href^="#"])').forEach(a => { const to = new URL(a.href); if (to.href.startsWith(site)) { to.search = location.search; a.href = to; } });
  // A day is open when each day before it is solved.
  const first = days => days.find(d => !solved.has(d));
  const stateOf = (d, days) => solved.has(d) ? word() : d === first(days) ? 'open' : 'locked';

  // Each page knows the days: known.js has the folder of each one, in order.
  const folders = Object.keys(KNOWN.days), days = folders.map(f => parseInt(f, 10));
  const link = d => `${up}days/${folders[days.indexOf(d)]}/index.html${guest ? location.search : ''}`;
  // The kitchen: which parts are open, by day. A day in this list has the mark "peeked". It is in this
  // browser only, and nothing that decides if a day is solved or open reads it.
  const KITCHEN = 'chips-kitchen';
  let peeks = {};
  const getPeeks = () => { if (guest) return peeks; try { const p = JSON.parse(localStorage.getItem(KITCHEN)); return p && typeof p === 'object' ? p : {}; } catch { return peeks; } };
  const keepPeeks = p => { peeks = p; if (guest) return; try { localStorage.setItem(KITCHEN, JSON.stringify(p)); } catch { /* private mode: all is closed the next time */ } };
  // A link with ?fork= shows the days of somebody else. So it shows no mark of yours, and it keeps none.
  const peeked = d => !guest && Object.hasOwn(peeks, d);
  const watchPeeks = paint => {
    const again = () => { peeks = getPeeks(); paint(); };
    again(); addEventListener('storage', again); addEventListener('pageshow', e => { if (e.persisted) again(); });
  };
  const rows = [...document.querySelectorAll('.full [data-day]')], board = document.querySelector('.now'), shown = board?.children.length;
  // The pipeline says that a day is done. A player only marks it.
  const label = s => s === 'solved' ? 'done' : s;
  const serving = document.querySelector('.serving');
  const paintList = () => {
    where();
    rows.forEach(r => {
      const s = stateOf(+r.dataset.day, days), e = r.querySelector('.state');
      const a = r.querySelector('a'), mine = peeked(+r.dataset.day), here = r.querySelector('.serving');
      // A person who hears the page gets the new state too, and "Now serving" is only in the row of the open day.
      a.setAttribute('aria-label', a.getAttribute('aria-label').replace(/[^,]*$/, ` ${label(s)}${mine ? ' (peeked)' : ''}`));
      r.querySelector('.peeked')?.remove();
      if (mine) { const m = document.createElement('span'); m.className = 'peeked'; m.textContent = 'peeked'; r.querySelector('.t').append(m); }
      if (s !== 'open') here?.remove(); else if (!here) r.append(serving.cloneNode(true));
      e.textContent = label(s); e.className = 'state ' + s; r.className = s === 'open' ? 'open-row' : s === 'locked' ? 'locked-row' : 'done-row';
    });
    const n = days.filter(d => solved.has(d)).length, next = first(days), start = document.getElementById('start');
    // The board shows the open day and the few after it, and the full menu below it has all days.
    if (board) {
      const from = next === undefined ? days.length : days.indexOf(next), to = Math.min(from + shown, rows.length);
      document.querySelector('.next').hidden = next === undefined;
      board.replaceChildren(...rows.slice(to - shown, to).map(r => {
        // The marks are in the full menu only.
        const c = r.cloneNode(true), a = c.querySelector('a');
        c.querySelector('.peeked')?.remove(); a.setAttribute('aria-label', a.getAttribute('aria-label').replace(' (peeked)', ''));
        return c;
      }));
      document.querySelector('.peeks').hidden = !days.some(peeked);
    }
    document.getElementById('score').textContent = n ? (state ? `${state.fork} solved ${n} of ${days.length}.` : `You marked ${n} of ${days.length}.`) : '';
    if (!start) return;
    if (next !== undefined) { start.textContent = n ? `Go on with day ${next}` : `Start with day ${next}`; start.href = link(next); }
    else { start.textContent = `All missions ${word()}`; start.href = `index.html${guest ? location.search : ''}#missions`; }
  };

  const briefing = document.querySelector('.briefing');
  if (briefing) {
    const day = +briefing.dataset.day, button = document.querySelector('.solve'), find = q => document.querySelector('.after-puzzle ' + q), lock = briefing.querySelector('.lock');
    let broken = false;
    const paint = () => {
      where();
      const done = solved.has(day), before = days.filter(d => d < day);
      const locked = !done && before.some(d => !solved.has(d)), e = briefing.querySelector('.state');
      const s = done ? word() : locked ? 'locked' : 'open';
      e.textContent = s === 'open' ? 'now serving' : s; e.className = 'state ' + s;
      lock.hidden = !locked || broken;
      briefing.querySelector('.peek').hidden = !locked || !broken;
      document.querySelectorAll('.open:not(.state)').forEach(x => { x.hidden = locked && !broken; });
      const next = document.querySelector('.steps .after'), ready = done && before.every(d => solved.has(d)), by = find('.by-fork');
      const opens = next && ready ? ` Day ${days.find(d => d > day)} is open.` : '';
      find('.push').hidden = alone(); find('.choose').hidden = !!state || alone(); find('.alone').hidden = !alone(); find('.ask').hidden = !state;
      by.replaceChildren();
      const line = (text, href) => { const p = document.createElement('p'); if (href) { const a = document.createElement('a'); a.href = href; a.textContent = text; p.append(a); } else p.textContent = text; by.append(p); };
      if (state) {
        line(`The pipeline of ${state.fork} says: day ${day} is ${done ? 'solved' : 'not solved yet'}.${opens}`);
        if (state.url) line(state.commit ? `See the pipeline of commit ${state.commit}` : `See ${state.fork}`, state.url);
        state.notes.forEach(n => line(n));
      }
      find('.result').textContent = done && !state ? `You marked day ${day}.${opens}` : '';
      button.textContent = done ? 'Take that back' : `All cases pass: mark day ${day}`;
      button.classList.toggle('quiet', done);
      if (next) next.classList.toggle('ready', ready);
    };
    briefing.querySelector('.break').onclick = () => { broken = true; paint(); briefing.querySelector('.peek').focus({ preventScroll: true }); document.getElementById('main').scrollIntoView(); };
    button.onclick = () => { const had = solved.has(day); solved = load(); had ? solved.delete(day) : solved.add(day); broken = true; save(solved); paint(); };
    find('.choose button').onclick = () => { goAlone(); paint(); button.focus(); };
    find('.ask button').onclick = () => { find('.by-fork').textContent = `I ask GitHub about ${state.fork}.`; refresh(true, paint); };
    // A link to a part that the lock hides opens the lock, or the link would go nowhere. The kitchen and
    // the top of the text are outside the lock, and a link to them opens nothing.
    const wanted = location.hash && document.getElementById(location.hash.slice(1));
    if (wanted && wanted.closest('.open:not(.state)')) broken = true;
    paint(); refresh(false, paint); watch(paint);
    const parts = [...document.querySelectorAll('[data-step]')], mark = briefing.querySelector('.peeked'), clear = briefing.querySelector('.clear');
    if (parts.length) {
      const had = getPeeks()[day];
      parts.forEach(p => { p.open = Array.isArray(had) && had.includes(p.dataset.step); });
      // To open a part adds the day, and to close one never does. So "Clear" holds, in another tab too.
      parts.forEach(p => p.addEventListener('toggle', () => {
        const all = getPeeks(), open = parts.filter(x => x.open).map(x => x.dataset.step);
        if (p.open || Object.hasOwn(all, day)) { keepPeeks({ ...all, [day]: open }); paintMark(); }
      }));
      const paintMark = () => { mark.hidden = clear.hidden = !peeked(day); };
      clear.onclick = () => { const all = { ...getPeeks() }; delete all[day]; keepPeeks(all); parts.forEach(p => { p.open = false; }); paintMark(); document.querySelector('a[href="#kitchen"]').focus(); };
      watchPeeks(paintMark);
    }
    // The cases are in a closed list, so a link to one case opens it.
    if (wanted) { const list = wanted.closest('details'); if (list && wanted.id !== 'kitchen') list.open = true; wanted.scrollIntoView(); }
  }

  const form = document.querySelector('#terminal form');
  if (form) {
    const log = document.getElementById('log'), input = document.getElementById('command'), past = [];
    const lines = form.parentElement;
    let at = 0;
    const say = (text, tag) => { const e = document.createElement(tag || 'span'); e.textContent = text + '\n'; log.append(e); };
    const commands = {
      help: () => say('ls              show the missions\nopen <day>      open a mission\nfork <name>     follow your fork on GitHub\nalone           play without a fork\nsolve <day>     mark a day, without a fork\nstatus          show how far you are\nreset           forget your marks\nclear           clean the screen\nchips           ask chips'),
      ls: () => rows.forEach(r => { const d = +r.dataset.day; say(`${String(d).padStart(2, '0')}  ${stateOf(d, days).padEnd(6)}  ${r.querySelector('.t').firstChild.textContent}`); }),
      open: d => { if (!days.includes(d)) return say('open: give the number of a mission, such as: open 1', 'em'); location.href = link(d); },
      solve: d => {
        if (state) return say(`Your fork is the source of truth. Push to ${state.fork}, and its pipeline decides.`, 'em');
        if (!alone()) return say('The pipeline of your fork decides that. Type: fork <name>. Do you have no fork? Type: alone', 'em');
        if (!days.includes(d)) return say('solve: give the number of a mission, such as: solve 0', 'em');
        solved.add(d); save(solved); paintList(); say(`Day ${d} is marked, because you say so. Did all its cases pass?`);
      },
      status: () => say(`${days.filter(d => solved.has(d)).length} of ${days.length} missions ${word()}`),
      alone: () => { if (state) return say(`You follow ${state.fork}. Press Stop on the page How to play first.`, 'em'); goAlone(); say('You play without a fork, so you mark the missions yourself: solve <day>'); },
      fork: (d, text) => { const f = Fork.name(text || ''); if (!f) return say('fork: give the name of your fork, such as: fork ana/chips-play', 'em'); follow(f); say(`I ask GitHub about ${f}.`); },
      reset: () => { if (state) return say('Your fork is the source of truth. Press Stop on the page How to play first.', 'em'); solved = new Set(); save(solved); chose = false; try { localStorage.removeItem(ALONE); } catch { /* private mode */ } paintList(); say('Nothing is marked now.'); },
      clear: () => log.replaceChildren(),
      chips: () => say('chips: this page has no chips. Build it yourself: open 0', 'em'),
      hack: () => say('There is no back door. That is the idea.'),
      sudo: () => say('No. chips has no special users.', 'em'),
    };
    commands.cat = commands.cd = commands.open; commands.dir = commands.ls;
    form.hidden = false;
    const run = line => {
      past.push(line); at = past.length; say('$ ' + line, 'b');
      const [name, arg] = line.toLowerCase().split(/\s+/);
      if (Object.hasOwn(commands, name)) commands[name](/^\d+$/.test(arg || '') ? +arg : undefined, arg);
      else say(`${name}: unknown command. Type help.`, 'em');
      lines.scrollTop = lines.scrollHeight;
    };
    form.onsubmit = e => { e.preventDefault(); const line = input.value.trim(); input.value = ''; if (line) run(line); };
    const words = document.querySelector('.try'); words.hidden = false;
    words.querySelectorAll('button').forEach(b => { b.onclick = () => run(b.textContent); });
    input.onkeydown = e => {
      if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
      e.preventDefault(); at = Math.max(0, Math.min(past.length, at + (e.key === 'ArrowUp' ? -1 : 1))); input.value = past[at] || '';
    };
    // A click anywhere in the terminal goes to the prompt, but not when you mark text to copy it.
    lines.onclick = () => { if (getSelection().isCollapsed) input.focus({ preventScroll: true }); };
  }
  // The path without code has a list of its own, so that reading a day never opens a mission.
  const READ = 'chips-read';
  const page = document.querySelector('.follow'), questions = [...document.querySelectorAll('.questions li')];
  if (page || questions.length) {
    let read = new Set();
    const get = () => { try { return new Set(JSON.parse(localStorage.getItem(READ)) || []); } catch { return new Set(read); } };
    const paint = () => {
      if (page) {
        const day = +page.dataset.day, done = read.has(day), button = page.querySelector('.read');
        button.textContent = done ? 'Take that back' : `Mark day ${day} as read`; button.classList.toggle('quiet', done);
        page.querySelector('.result').textContent = done ? `You read day ${day}.` : '';
        document.querySelector('.steps .after').classList.toggle('ready', done);
        return;
      }
      questions.forEach(q => { const e = q.querySelector('.state'), done = read.has(+q.dataset.day); e.textContent = done ? 'read' : ''; e.className = done ? 'state read' : 'state'; });
      const all = questions.map(q => +q.dataset.day), n = all.filter(d => read.has(d)).length, next = all.find(d => !read.has(d)) ?? all[0];
      if (n) document.getElementById('follow-score').textContent = `You read ${n} of ${all.length}. This browser remembers it, and nobody else sees it.`;
      const start = document.getElementById('follow-start');
      start.textContent = n === all.length ? 'Read day 0 again' : `Read day ${next}`; start.href = questions[all.indexOf(next)].querySelector('a').getAttribute('href');
    };
    if (page) {
      page.querySelector('.mark').hidden = false;
      page.querySelector('.read').onclick = () => { const day = +page.dataset.day; const had = read.has(day); read = get(); had ? read.delete(day) : read.add(day); try { localStorage.setItem(READ, JSON.stringify([...read])); } catch { /* private mode */ } paint(); };
    }
    const again = () => { read = get(); paint(); };
    again(); addEventListener('storage', again); addEventListener('pageshow', e => { if (e.persisted) again(); });
  }
  const box = document.getElementById('fork');
  const paintFork = () => {
    paintList();
    const field = box?.querySelector('input'), out = document.getElementById('fork-state');
    if (box) {
      box.querySelector('.again').hidden = box.querySelector('.stop').hidden = !state;
      // The command to get the files has the name of your fork, so you can copy it as it is.
      document.querySelector('.fork-name').textContent = state && !guest ? state.fork : 'YOUR-NAME/chips-play';
      document.querySelector('.own').hidden = !!state && !guest;
      if (document.activeElement !== field) field.value = state ? state.fork : '';
    }
    out.replaceChildren();
    if (!state) return;
    const line = (text, href) => { const p = document.createElement('p'); if (href) { const a = document.createElement('a'); a.href = href; a.textContent = text; p.append(a); } else p.textContent = text; out.append(p); };
    if (state.url) line(state.commit ? `${state.fork}, pipeline of commit ${state.commit}` : state.fork, state.url);
    else line(`I ask GitHub about ${state.fork}.`);
    state.notes.forEach(n => line(n));
    // The form is on another page than the board.
    if (!box) line('Ask again or stop', `how-to-play.html${guest ? location.search : ''}#in-your-fork`);
  };
  const follow = f => { if (guest) { location.search = '?fork=' + encodeURIComponent(f); return; } state = { fork: f, solved: [], notes: [] }; keep(state); solved = load(); paintFork(); refresh(true, paintFork); };
  if (box) {
    box.hidden = false;
    box.onsubmit = e => {
      e.preventDefault();
      const f = Fork.name(box.querySelector('input').value);
      if (f) follow(f); else document.getElementById('fork-state').textContent = 'Give the name of your fork, such as ana/chips-play.';
    };
    box.querySelector('.again').onclick = () => refresh(true, paintFork);
    box.querySelector('.stop').onclick = () => { if (guest) { location.search = ''; return; } state = null; keep(null); solved = load(); paintFork(); box.querySelector('input').focus(); };
  }
  if (rows.length || box) {
    if (rows.length) document.querySelector('.peeks button').onclick = () => { keepPeeks({}); paintList(); document.querySelector('.full summary').focus(); };
    watchPeeks(paintFork); refresh(false, paintFork); watch(paintFork);
  }
}
