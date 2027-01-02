// Tests fork.js with a GitHub that is not there: node site/tests/fork.js
const Fork = require('../static/fork.js'), assert = require('node:assert');
const known = { judge: ['J'], pipeline: ['P'], days: { '00-a': ['A0'], '01-b': ['B0', 'B1'], '02-c': ['C0'] } };
const github = (o = {}) => {
  const sha = 'c'.repeat(40), runs = o.runs ?? [{ id: 7, status: 'completed', head_sha: sha, html_url: 'https://github.com/ana/chips-play/actions/runs/7' }];
  const e = (path, s) => ({ path, sha: s }), jobs = o.jobs ?? { 'Find the days': 'success', 'Day 0': 'success', 'Day 1': 'success', 'Day 2': 'failure' };
  const pages = {
    'ana/chips-play/actions/workflows/days.yml/runs?branch=main&event=push&per_page=20': { workflow_runs: runs },
    'ana/chips-play/actions/runs/7/jobs?per_page=100': { jobs: Object.entries(jobs).map(([name, conclusion]) => ({ name, conclusion })) },
    [`ana/chips-play/git/trees/${sha}`]: { tree: [e('.github', o.pipeline ?? 'P'), e('days', 'D')] },
    'ana/chips-play/git/trees/D': { tree: [e('00-a', 'A0'), e('01-b', o.day1 ?? 'B0'), e('02-c', 'C0'), e('run.rs', o.judge ?? 'J')] },
  };
  return async url => {
    if (o.offline) throw new TypeError('no network');
    const page = pages[url.replace('https://api.github.com/repos/', '')], status = o.status ?? (page ? 200 : 404);
    return { status, ok: status === 200, headers: new Map([['x-ratelimit-reset', '1800000000']]), json: async () => page };
  };
};
const tell = (o, fork = 'ana/chips-play') => Fork.progress(fork, known, github(o));
(async () => {
  for (const [text, name] of [['ana', 'ana/chips-play'], [' ana/chips-play ', 'ana/chips-play'], ['ana/my.chips', 'ana/my.chips'], ['https://github.com/ana/chips-play', 'ana/chips-play'], ['https://github.com/ana/chips-play.git', 'ana/chips-play'], ['https://github.com/ana/chips-play/', 'ana/chips-play'],
    ['', null], ['a b', null], ['ana/chips-play/actions', null], ['ana/..', null], ['ana/chips-play?x=1', null], ['https://evil.example/ana/chips-play', null], ['<b>', null]]) assert.equal(Fork.name(text), name, text);
  let p = await tell(); assert.deepEqual([p.solved, p.notes, p.commit], [[0, 1], [], 'ccccccc']);
  assert.deepEqual((await tell({ day1: 'B1' })).solved, [0, 1], 'an older version of a day counts');
  p = await tell({ day1: 'X' }); assert.deepEqual(p.solved, [0]); assert.match(p.notes[0], /count: 1\./);
  for (const o of [{ judge: 'X' }, { pipeline: 'X' }]) { p = await tell(o); assert.deepEqual(p.solved, []); assert.match(p.notes[0], /no day counts/); }
  const done = { id: 7, status: 'completed', head_sha: 'c'.repeat(40), html_url: 'u' }, busy = { id: 8, status: 'in_progress' };
  p = await tell({ runs: [busy, done] }); assert.deepEqual(p.solved, [0, 1]); assert.match(p.notes[0], /newer pipeline/);
  const gone = { ...done, id: 9, conclusion: 'cancelled' }, good = { ...done, conclusion: 'success' };
  p = await tell({ runs: [gone, good] }); assert.deepEqual(p.solved, [0, 1], 'a cancelled pipeline takes nothing away'); assert.match(p.notes[0], /newest pipeline was cancelled/); assert.equal(p.notes.length, 1);
  p = await tell({ runs: [busy, gone, good] }); assert.deepEqual(p.solved, [0, 1]); assert.match(p.notes[0], /newer pipeline/); assert.equal(p.notes.length, 1);
  p = await tell({ runs: [{ ...gone, id: 7 }] }); assert.deepEqual(p.solved, [0, 1], 'the days of a cancelled pipeline count when there is no other one'); assert.match(p.notes[0], /was cancelled/);
  p = await tell({ runs: [{ ...done, conclusion: 'failure' }, { ...good, id: 6 }] }); assert.deepEqual([p.solved, p.notes], [[0, 1], []], 'a failed pipeline still counts as the newest');
  assert.match((await tell({ runs: [busy] })).notes[0], /not finished/); assert.match((await tell({ runs: [] })).notes[0], /no pipeline/);
  assert.match((await tell({}, 'ben/chips-play')).notes[0], /no public fork/);
  assert.deepEqual((await tell({ jobs: { 'Day 1': 'cancelled', 'Day 12x': 'success', 'My Day 0': 'success', 'Day 9': 'success' } })).solved, [], 'only our jobs and our days count');
  await assert.rejects(tell({ status: 403 }), /60 questions/); await assert.rejects(tell({ status: 500 }), /error 500/); await assert.rejects(tell({ offline: true }), /online/);
  console.log('fork.js: all good');
})().catch(e => { console.error(e); process.exit(1); });
