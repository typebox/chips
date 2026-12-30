// The list of solved missions, the locks and the terminal of the front page. Each page can be read
// without this file. With a fork, its pipeline says what is solved. Without one, you say it, and the
// list stays in this browser.
{
  const KEY = 'chips-solved';
  const FORK = 'chips-fork';
  const kept = () => { try { return JSON.parse(localStorage.getItem(FORK)); } catch { return null; } };
  const keep = v => { try { v ? localStorage.setItem(FORK, JSON.stringify(v)) : localStorage.removeItem(FORK); } catch { /* private mode */ } };
  // A link with ?fork=name/chips shows the progress of that fork, and it does not change yours.
  const guest = Fork.name(new URLSearchParams(location.search).get('fork') || '');
  let state = guest ? { fork: guest, solved: [], notes: [] } : kept();
  const load = () => { if (state) return new Set(state.solved); try { return new Set(JSON.parse(localStorage.getItem(KEY)) || []); } catch { return new Set(); } };
  const save = s => { try { localStorage.setItem(KEY, JSON.stringify([...s])); } catch { /* private mode: nothing is kept */ } };
  // Asks GitHub again when the last answer is older than a minute, or when you want it.
  const refresh = async (now, painted) => {
    if (!state || (!now && Date.now() - (state.at || 0) < 60000)) return painted();
    const asked = state;
    try { const p = await Fork.progress(asked.fork, KNOWN, fetch.bind(window)); if (state === asked) state = { ...p, at: Date.now() }; }
    catch (e) { if (state === asked) state = { ...asked, notes: [e.message, 'This is the last answer that chips has.'], at: 0 }; }
    if (!guest && state) keep(state);
    solved = load(); painted();
  };
  let solved = load();
  // A day is open when each day before it is solved.
  const first = days => days.find(d => !solved.has(d));
  const stateOf = (d, days) => solved.has(d) ? 'solved' : d === first(days) ? 'open' : 'locked';

  const rows = [...document.querySelectorAll('.missions li')];
  const days = rows.map(r => +r.dataset.day);
  const paintList = () => {
    rows.forEach(r => {
      const s = stateOf(+r.dataset.day, days), e = r.querySelector('.state');
      e.textContent = s; e.className = 'state ' + s; r.classList.toggle('locked-row', s === 'locked');
    });
    const n = days.filter(d => solved.has(d)).length, next = first(days), start = document.getElementById('start');
    document.getElementById('score').textContent = n ? `You solved ${n} of ${days.length}.` : '';
    if (next !== undefined) {
      start.textContent = n ? `Go on with day ${next}` : `Start with day ${next}`;
      start.href = rows[days.indexOf(next)].querySelector('a').getAttribute('href');
    } else { start.textContent = 'All missions solved'; start.href = '#missions'; }
  };

  const briefing = document.querySelector('.briefing');
  if (briefing) {
    const day = +briefing.dataset.day, button = document.querySelector('.solve'), lock = briefing.querySelector('.lock');
    let broken = false;
    const paint = () => {
      const done = solved.has(day), before = Array.from({ length: day }, (_, i) => i);
      const locked = !done && before.some(d => !solved.has(d)), e = briefing.querySelector('.state');
      const s = done ? 'solved' : locked ? 'locked' : 'open';
      e.textContent = s; e.className = 'state ' + s;
      lock.hidden = !locked || broken;
      briefing.querySelector('.peek').hidden = !locked || !broken;
      document.querySelectorAll('.open:not(.state)').forEach(x => { x.hidden = locked && !broken; });
      button.hidden = !!state;
      briefing.parentElement.querySelector('.by-fork').textContent = state ? `The pipeline of ${state.fork} says: day ${day} is ${done ? 'solved' : 'not solved yet'}.` : '';
      const next = document.querySelector('.steps .after');
      document.querySelector('.result').textContent = done && !state ? `Day ${day} is solved.${next && before.every(d => solved.has(d)) ? ` Day ${day + 1} is open.` : ''}` : '';
      button.textContent = done ? 'Take that back' : `My build passes: mark day ${day} as solved`;
      button.classList.toggle('quiet', done);
      if (next) next.classList.toggle('ready', done && before.every(d => solved.has(d)));
    };
    briefing.querySelector('.break').onclick = () => { broken = true; paint(); document.getElementById('main').scrollIntoView(); };
    button.onclick = () => { solved = load(); solved.has(day) ? solved.delete(day) : solved.add(day); broken = true; save(solved); paint(); };
    // A link to a part of a locked page opens the lock, or the link would go nowhere.
    if (location.hash) broken = true;
    paint(); refresh(false, paint);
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
      help: () => say('ls              show the missions\nopen <day>      open a mission\nsolve <day>     mark a mission as solved\nfork <name>     follow your fork on GitHub\nstatus          show how far you are\nreset           forget what you solved\nclear           clean the screen\nchips           ask chips'),
      ls: () => rows.forEach(r => { const d = +r.dataset.day; say(`${String(d).padStart(2, '0')}  ${stateOf(d, days).padEnd(6)}  ${r.querySelector('.t').textContent}`); }),
      open: d => { if (!days.includes(d)) return say('open: give the number of a mission, such as: open 1', 'em'); location.href = link(d); },
      solve: d => {
        if (state) return say(`Your fork is the source of truth. Push to ${state.fork}, and its pipeline decides.`, 'em');
        if (!days.includes(d)) return say('solve: give the number of a mission, such as: solve 0', 'em');
        solved.add(d); save(solved); paintList(); say(`Day ${d} is solved, because you say so. Did all its cases pass?`);
      },
      status: () => say(`${days.filter(d => solved.has(d)).length} of ${days.length} missions solved`),
      fork: (d, text) => { const f = Fork.name(text || ''); if (!f) return say('fork: give the name of your fork, such as: fork ana/chips', 'em'); follow(f); say(`I ask GitHub about ${f}.`); },
      reset: () => { if (state) return say('Your fork is the source of truth. Stop following it first.', 'em'); solved = new Set(); save(solved); paintList(); say('Nothing is solved now.'); },
      clear: () => log.replaceChildren(),
      chips: () => say('chips: this page has no chips. Build it yourself: open 0', 'em'),
      hack: () => say('There is no back door. That is the idea.'),
      sudo: () => say('No. chips has no special users.', 'em'),
    };
    commands.cat = commands.cd = commands.open; commands.dir = commands.ls;
    form.hidden = false;
    form.onsubmit = e => {
      e.preventDefault();
      const line = input.value.trim(); input.value = '';
      if (!line) return;
      past.push(line); at = past.length; say('$ ' + line, 'b');
      const [name, arg] = line.toLowerCase().split(/\s+/);
      if (Object.hasOwn(commands, name)) commands[name](/^\d+$/.test(arg || '') ? +arg : undefined, arg);
      else say(`${name}: unknown command. Type help.`, 'em');
      lines.scrollTop = lines.scrollHeight;
    };
    input.onkeydown = e => {
      if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
      e.preventDefault(); at = Math.max(0, Math.min(past.length, at + (e.key === 'ArrowUp' ? -1 : 1))); input.value = past[at] || '';
    };
    // A click anywhere in the terminal goes to the prompt, but not when you mark text to copy it.
    lines.onclick = () => { if (getSelection().isCollapsed) input.focus({ preventScroll: true }); };
  }
  const box = document.getElementById('fork');
  const paintFork = () => {
    paintList();
    const field = box.querySelector('input'), out = document.getElementById('fork-state');
    box.querySelector('.again').hidden = box.querySelector('.stop').hidden = !state;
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
      if (f) follow(f); else document.getElementById('fork-state').textContent = 'Give the name of your fork, such as ana/chips.';
    };
    box.querySelector('.again').onclick = () => refresh(true, paintFork);
    box.querySelector('.stop').onclick = () => { if (guest) { location.search = ''; return; } state = null; keep(null); solved = load(); paintFork(); };
  }
  if (rows.length) {
    paintFork(); refresh(false, paintFork);
    // Another tab, or a step back from a mission, can change the list.
    const again = () => { if (!guest) state = kept(); solved = load(); paintFork(); };
    addEventListener('storage', again); addEventListener('pageshow', again);
  }
}
