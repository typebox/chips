// Asks GitHub how far a fork is. The last finished pipeline of its branch `main` is the source of
// truth, so there is no database and no login. `KNOWN` comes from known.js: the fingerprints that
// Git gives to each day, to the judge and to the pipeline of this repository, in each version.
const Fork = {
  // `me`, `me/chips-play` and the address of the page on GitHub are all fine.
  name(text) {
    const m = /^(?:https?:\/\/(?:www\.)?github\.com\/)?([A-Za-z0-9-]+)(?:\/([\w.-]+?))?(?:\.git)?\/?$/.exec(text.trim());
    return m && !/^\.*$/.test(m[2] ?? 'chips-play') ? `${m[1]}/${m[2] ?? 'chips-play'}` : null;
  },
  async ask(path, get) {
    let r;
    try { r = await get('https://api.github.com/repos/' + path, { headers: { Accept: 'application/vnd.github+json' } }); }
    catch { throw new Error('GitHub does not answer. Are you online?'); }
    if (r.status === 403 || r.status === 429) {
      const at = r.headers.get('x-ratelimit-reset');
      throw new Error('GitHub takes only 60 questions in an hour from one address.' + (at ? ` Try again at ${new Date(at * 1000).toLocaleTimeString()}.` : ''));
    }
    if (r.status === 404) return null;
    if (!r.ok) throw new Error(`GitHub answers with the error ${r.status}.`);
    return r.json();
  },
  // The answer: the solved days, the page of the pipeline, and notes for the player.
  async progress(fork, known, get) {
    const notes = [], none = note => ({ fork, solved: [], url: `https://github.com/${fork}`, notes: [note] });
    const found = await this.ask(`${fork}/actions/workflows/days.yml/runs?branch=main&event=push&per_page=20`, get);
    if (!found) return none('GitHub has no public fork with this name, or its pipelines are off. Look at the tab Actions of your fork.');
    // Somebody can cancel a pipeline before it runs a day, so one that ran to its end comes first.
    const runs = found.workflow_runs, [last] = runs, ended = runs.filter(r => r.status === 'completed');
    const run = ended.find(r => r.conclusion !== 'cancelled') ?? ended[0];
    if (!run) return none(last ? 'The first pipeline is not finished yet.' : 'There is no pipeline on the branch main yet. Turn on Actions in your fork, and push one change.');
    if (last.status !== 'completed') notes.push('A newer pipeline is not finished yet. This is the one before it.');
    else if (last.conclusion === 'cancelled') notes.push(run === last ? 'This pipeline was cancelled, so a day can be missing. Run it again.' : 'The newest pipeline was cancelled. This is the one before it.');
    const [jobs, tree] = await Promise.all([
      this.ask(`${fork}/actions/runs/${run.id}/jobs?per_page=100`, get), this.ask(`${fork}/git/trees/${run.head_sha}`, get)]);
    const of = (t, name) => t?.tree.find(e => e.path === name)?.sha;
    const days = of(tree, 'days') && await this.ask(`${fork}/git/trees/${of(tree, 'days')}`, get);
    if (!jobs || !days) return none('GitHub does not show the files of this pipeline.');
    let solved = jobs.jobs.filter(j => j.conclusion === 'success').map(j => /^Day (\d+)$/.exec(j.name)).filter(Boolean).map(m => +m[1]);
    if (!known.judge.includes(of(days, 'run.rs')) || !known.pipeline.includes(of(tree, '.github'))) {
      solved = []; notes.push('days/run.rs or .github is not the one of chips, so no day counts.');
    }
    const ours = d => Object.entries(known.days).some(([folder, all]) => +folder.slice(0, 2) === d && all.includes(of(days, folder)));
    const changed = solved.filter(d => !ours(d));
    if (changed.length) notes.push(`The files of these days are not the ones of chips, so they do not count: ${changed.join(', ')}.`);
    return { fork, solved: solved.filter(ours).sort((a, b) => a - b), url: run.html_url, commit: run.head_sha.slice(0, 7), notes };
  },
};
if (typeof module !== 'undefined') module.exports = Fork;
