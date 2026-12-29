// The list of solved missions, the locks and the terminal of the front page. Each page can be read
// without this file. The solved missions stay in this browser.
{
  const KEY = 'chips-solved';
  const load = () => { try { return new Set(JSON.parse(localStorage.getItem(KEY)) || []); } catch { return new Set(); } };
  const save = s => { try { localStorage.setItem(KEY, JSON.stringify([...s])); } catch { /* private mode: nothing is kept */ } };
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
      const locked = !done && !broken && before.some(d => !solved.has(d)), e = briefing.querySelector('.state');
      const s = done ? 'solved' : locked ? 'locked' : 'open';
      e.textContent = s; e.className = 'state ' + s;
      lock.hidden = !locked;
      document.querySelectorAll('.open:not(.state)').forEach(x => { x.hidden = locked; });
      button.textContent = done ? `Day ${day} is solved. Take that back` : `My build passes: mark day ${day} as solved`;
    };
    briefing.querySelector('.break').onclick = () => { broken = true; paint(); document.getElementById('main').scrollIntoView(); };
    button.onclick = () => { solved = load(); solved.has(day) ? solved.delete(day) : solved.add(day); broken = true; save(solved); paint(); };
    // A link to a part of a locked page opens the lock, or the link would go nowhere.
    if (location.hash) broken = true;
    paint();
  }

  const form = document.querySelector('#terminal form');
  if (form) {
    const log = document.getElementById('log'), input = document.getElementById('command'), past = [];
    let at = 0;
    const say = (text, tag) => { const e = document.createElement(tag || 'span'); e.textContent = text + '\n'; log.append(e); };
    const link = d => rows[days.indexOf(d)].querySelector('a').getAttribute('href');
    const commands = {
      help: () => say('ls              show the missions\nopen <day>      open a mission\nsolve <day>     mark a mission as solved\nstatus          show how far you are\nreset           forget what you solved\nclear           clean the screen\nchips           ask chips'),
      ls: () => rows.forEach(r => { const d = +r.dataset.day; say(`${String(d).padStart(2, '0')}  ${stateOf(d, days).padEnd(6)}  ${r.querySelector('.t').textContent}`); }),
      open: d => { if (!days.includes(d)) return say('open: give the number of a mission, such as: open 1', 'em'); location.href = link(d); },
      solve: d => {
        if (!days.includes(d)) return say('solve: give the number of a mission, such as: solve 0', 'em');
        solved.add(d); save(solved); paintList(); say(`Day ${d} is solved, because you say so. The cases are the judge.`);
      },
      status: () => say(`${days.filter(d => solved.has(d)).length} of ${days.length} missions solved`),
      reset: () => { solved = new Set(); save(solved); paintList(); say('Nothing is solved now.'); },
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
      if (Object.hasOwn(commands, name)) commands[name](/^\d+$/.test(arg || '') ? +arg : undefined);
      else say(`${name}: unknown command. Type help.`, 'em');
      log.scrollTop = log.scrollHeight;
    };
    input.onkeydown = e => {
      if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
      e.preventDefault(); at = Math.max(0, Math.min(past.length, at + (e.key === 'ArrowUp' ? -1 : 1))); input.value = past[at] || '';
    };
    log.scrollTop = 0;
  }
  if (rows.length) {
    paintList();
    // Another tab, or a step back from a mission, can change the list.
    const again = () => { solved = load(); paintList(); };
    addEventListener('storage', again); addEventListener('pageshow', again);
  }
}
