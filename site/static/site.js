// The list of solved missions, the locks and the terminal of the front page. Each page can be read
// without this file. The pipeline of your fork says what is solved. When you choose to play without a
// fork, you mark a mission yourself, and the marks stay in this browser.
{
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
  // A player who has a fork, or who plays without one, knows where to work.
  const where = () => document.querySelectorAll('.where').forEach(e => { e.hidden = alone() || !!state && !guest; });
  // Another tab can change the list, and a step back can show a page from before a change.
  const watch = paint => {
    const again = () => { const now = kept(); if (!guest && now !== undefined) state = now; solved = load(); paint(); };
    addEventListener('storage', again);
    addEventListener('pageshow', e => { if (e.persisted) { again(); refresh(false, paint); } });
  };
  // A guest stays with the fork of the link.
  if (guest) document.querySelectorAll('.missions a, .steps a, .lock a').forEach(a => { const to = new URL(a.href); to.search = location.search; a.href = to; });
  // A day is open when each day before it is solved.
  const first = days => days.find(d => !solved.has(d));
  const stateOf = (d, days) => solved.has(d) ? word() : d === first(days) ? 'open' : 'locked';

  const rows = [...document.querySelectorAll('.front .missions li')];
  const days = rows.map(r => +r.dataset.day);
  // The list shows the open day and the few after it. The days before and after are one press away.
  const shown = document.querySelectorAll('.now li').length;
  const fold = () => {
    const past = document.querySelector('.past'), more = document.querySelector('.more'), next = first(days);
    const from = next === undefined ? 0 : Math.max(0, Math.min(days.indexOf(next), rows.length - shown)), to = from + shown;
    past.querySelector('ol').replaceChildren(...rows.slice(0, from)); document.querySelector('.now').replaceChildren(...rows.slice(from, to)); more.querySelector('ol').replaceChildren(...rows.slice(to));
    past.hidden = !from; past.querySelector('summary').textContent = from === 1 ? 'Show the day before' : `Show the ${from} days before`;
    more.hidden = to >= rows.length; more.querySelector('summary').textContent = from ? `Show the ${rows.length - to} days after` : `Show all ${rows.length} missions`;
  };
  const paintList = () => {
    where();
    rows.forEach(r => {
      const s = stateOf(+r.dataset.day, days), e = r.querySelector('.state');
      e.textContent = s; e.className = 'state ' + s; r.classList.toggle('locked-row', s === 'locked'); r.classList.toggle('open-row', s === 'open');
    });
    fold();
    const n = days.filter(d => solved.has(d)).length, next = first(days), start = document.getElementById('start');
    document.getElementById('score').textContent = n ? (state ? `${state.fork} solved ${n} of ${days.length}.` : `You marked ${n} of ${days.length}.`) : '';
    if (next !== undefined) {
      start.textContent = n ? `Go on with day ${next}` : `Start with day ${next}`;
      start.href = rows[days.indexOf(next)].querySelector('a').getAttribute('href');
    } else { start.textContent = `All missions ${word()}`; start.href = '#missions'; }
  };

  const briefing = document.querySelector('.briefing');
  if (briefing) {
    const day = +briefing.dataset.day, button = document.querySelector('.solve'), find = q => document.querySelector('.after-puzzle ' + q), lock = briefing.querySelector('.lock');
    let broken = false;
    const paint = () => {
      where();
      const done = solved.has(day), before = Array.from({ length: day }, (_, i) => i);
      const locked = !done && before.some(d => !solved.has(d)), e = briefing.querySelector('.state');
      const s = done ? word() : locked ? 'locked' : 'open';
      e.textContent = s; e.className = 'state ' + s;
      lock.hidden = !locked || broken;
      briefing.querySelector('.peek').hidden = !locked || !broken;
      document.querySelectorAll('.open:not(.state)').forEach(x => { x.hidden = locked && !broken; });
      const next = document.querySelector('.steps .after'), ready = done && before.every(d => solved.has(d)), by = find('.by-fork');
      const opens = next && ready ? ` Day ${day + 1} is open.` : '';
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
    briefing.querySelector('.break').onclick = () => { broken = true; paint(); document.getElementById('main').scrollIntoView(); };
    button.onclick = () => { const had = solved.has(day); solved = load(); had ? solved.delete(day) : solved.add(day); broken = true; save(solved); paint(); };
    find('.choose button').onclick = () => { goAlone(); paint(); button.focus(); };
    find('.ask button').onclick = () => { find('.by-fork').textContent = `I ask GitHub about ${state.fork}.`; refresh(true, paint); };
    // A link to a part of a locked page opens the lock, or the link would go nowhere.
    if (location.hash) broken = true;
    paint(); refresh(false, paint); watch(paint);
    // The cases are in a closed list, so a link to one case opens it.
    const wanted = location.hash && document.getElementById(location.hash.slice(1));
    if (wanted) { const list = wanted.closest('details'); if (list) list.open = true; wanted.scrollIntoView(); }
  }

  const form = document.querySelector('#terminal form');
  if (form) {
    const log = document.getElementById('log'), input = document.getElementById('command'), past = [];
    const lines = form.parentElement;
    let at = 0;
    const say = (text, tag) => { const e = document.createElement(tag || 'span'); e.textContent = text + '\n'; log.append(e); };
    const link = d => rows[days.indexOf(d)].querySelector('a').getAttribute('href');
    const commands = {
      help: () => say('ls              show the missions\nopen <day>      open a mission\nfork <name>     follow your fork on GitHub\nalone           play without a fork\nsolve <day>     mark a day, without a fork\nstatus          show how far you are\nreset           forget your marks\nclear           clean the screen\nchips           ask chips'),
      ls: () => rows.forEach(r => { const d = +r.dataset.day; say(`${String(d).padStart(2, '0')}  ${stateOf(d, days).padEnd(6)}  ${r.querySelector('.t').textContent}`); }),
      open: d => { if (!days.includes(d)) return say('open: give the number of a mission, such as: open 1', 'em'); location.href = link(d); },
      solve: d => {
        if (state) return say(`Your fork is the source of truth. Push to ${state.fork}, and its pipeline decides.`, 'em');
        if (!alone()) return say('The pipeline of your fork decides that. Type: fork <name>. Do you have no fork? Type: alone', 'em');
        if (!days.includes(d)) return say('solve: give the number of a mission, such as: solve 0', 'em');
        solved.add(d); save(solved); paintList(); say(`Day ${d} is marked, because you say so. Did all its cases pass?`);
      },
      status: () => say(`${days.filter(d => solved.has(d)).length} of ${days.length} missions ${word()}`),
      alone: () => { if (state) return say(`You follow ${state.fork}. Press Stop at the fork first.`, 'em'); goAlone(); say('You play without a fork, so you mark the missions yourself: solve <day>'); },
      fork: (d, text) => { const f = Fork.name(text || ''); if (!f) return say('fork: give the name of your fork, such as: fork ana/chips-play', 'em'); follow(f); say(`I ask GitHub about ${f}.`); },
      reset: () => { if (state) return say('Your fork is the source of truth. Stop following it first.', 'em'); solved = new Set(); save(solved); chose = false; try { localStorage.removeItem(ALONE); } catch { /* private mode */ } paintList(); say('Nothing is marked now.'); },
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
    const field = box.querySelector('input'), out = document.getElementById('fork-state');
    box.querySelector('.again').hidden = box.querySelector('.stop').hidden = !state;
    // The command to get the files has the name of your fork, so you can copy it as it is.
    document.querySelector('.fork-name').textContent = state && !guest ? state.fork : 'YOUR-NAME/chips-play';
    document.querySelector('.own').hidden = !!state && !guest;
    if (document.activeElement !== field) field.value = state ? state.fork : '';
    out.replaceChildren();
    if (!state) return;
    const line = (text, href) => { const p = document.createElement('p'); if (href) { const a = document.createElement('a'); a.href = href; a.textContent = text; p.append(a); } else p.textContent = text; out.append(p); };
    if (state.url) line(state.commit ? `${state.fork}, pipeline of commit ${state.commit}` : state.fork, state.url);
    else line(`I ask GitHub about ${state.fork}.`);
    state.notes.forEach(n => line(n));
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
    box.querySelector('.stop').onclick = () => { if (guest) { location.search = ''; return; } state = null; keep(null); solved = load(); paintFork(); };
  }
  if (rows.length) {
    paintFork(); refresh(false, paintFork); watch(paintFork);
  }
}
