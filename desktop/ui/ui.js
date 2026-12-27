'use strict';
// Draws the window. The app sends the state, and everything the user does goes back to it as a command.

const $ = id => document.getElementById(id);
const post = (c, more) => window.ipc.postMessage(JSON.stringify({ c, ...more }));
const PAGES = ['home', 'scan', 'quarantine', 'history', 'holes', 'news', 'update', 'settings'];

let state = null;
let page = 'home';
let scan = null;            // the scan that runs or ended last
let handled = new Map();    // what became of a finding, by its path
let tab = 'mine';
let data = {};              // news and vulnerabilities, once they were asked for
let kind = '';
let words = '';
let shown = 60;
let newsLang = '';
let checking = false;
let updating = '';          // "loading" or "installing"
let percent = 0;
let busy = '';              // which button waits for an answer
let site = null;
let drives = null;          // the drives of the computer, once they are known
let sort = '';              // which events of the history are shown
let events = 40;

const thai = () => state?.settings.lang !== 'en';
const t = key => TEXT[key]?.[thai() ? 0 : 1] ?? key;
const number = n => Number(n || 0).toLocaleString('en');

// Text only ever becomes text here, never markup, because names of files come from anywhere.
function el(name, props = {}, ...children) {
  const node = document.createElement(name);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith('aria') && key !== 'ariaLabel' || key === 'style') node.setAttribute(key.replace(/^aria([A-Z])/, (_, c) => 'aria-' + c.toLowerCase()), value);
    else node[key] = value;
  }
  node.append(...children.flat().filter(c => c !== null && c !== undefined && c !== false));
  return node;
}
function icon(name, extra = '') {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('class', 'i ' + extra);
  svg.setAttribute('aria-hidden', 'true');
  svg.append(document.createElementNS('http://www.w3.org/2000/svg', 'use'));
  svg.firstChild.setAttribute('href', '#' + name);
  return svg;
}
const button = (text, run, look = '', props = {}) => el('button', { className: 'btn ' + look, onclick: run, ...props }, text);
function toast(text) {
  $('toast').textContent = text;
  $('toast').classList.add('on');
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => $('toast').classList.remove('on'), 4000);
}
// Asks once more before something that cannot be undone.
const sure = (text, run) => button(text, e => {
  if (e.target.dataset.armed) return run();
  e.target.dataset.armed = '1';
  e.target.textContent = t('sure');
}, 'small');

function ago(time) {
  if (!time) return t('never');
  const s = Math.max(0, Date.now() / 1000 - time);
  if (s < 60) return t('now');
  if (s < 5400) return `${Math.round(s / 60)} ${t('minutes')}`;
  if (s < 129600) return `${Math.round(s / 3600)} ${t('hours')}`;
  return s < 864000 ? `${Math.round(s / 86400)} ${t('days')}` : new Date(time * 1000).toLocaleDateString(thai() ? 'th' : 'en', { day: 'numeric', month: 'short', year: 'numeric' });
}
const day = time => new Date(time * 1000).toLocaleDateString(thai() ? 'th' : 'en', { day: 'numeric', month: 'short', year: 'numeric' });
const base = path => path.split(/[\\/]/).pop();

// ---- What is wrong ----
function problems() {
  const h = state.health;
  if (!h?.checks) return 0;
  return h.programs.filter(p => p.holes.length).length + h.checks.filter(c => c.state === 'bad').length;
}

// ---- Frame ----
function draw() {
  if (!state) return;
  document.documentElement.lang = thai() ? 'th' : 'en';
  const theme = state.settings.theme;
  document.documentElement.classList.toggle('dark', theme === 'dark' || theme === 'auto' && matchMedia('(prefers-color-scheme: dark)').matches);
  if (document.body.classList.contains('small')) return drawAlert();
  const counts = { quarantine: state.quarantine.length, holes: problems(), update: updating === 'loading' ? `${percent}%` : state.release ? 1 : 0 };
  $('nav').replaceChildren(
    el('div', { className: 'brand' }, el('img', { src: 'logo.png', alt: '' }), el('span', {}, 'IngUn', el('small', {}, 'Antivirus'))),
    ...PAGES.map(p => el('button', { ariaLabel: t(p), title: t(p), onclick: () => go(p), ...(p === page && { ariaCurrent: 'page' }) }, icon(p), el('span', {}, t(p)), counts[p] ? el('span', { className: 'count' }, counts[p]) : null)),
    el('div', { className: 'state' }, el('span', { className: 'dot' + (state.guard ? '' : ' off') }), el('span', {}, t(state.guard ? 'watching' : 'notWatching'))));
  const focus = document.activeElement?.id, at = document.activeElement?.selectionStart;
  $('page').replaceChildren(...DRAW[page]().flat().filter(Boolean));
  if (focus && $(focus)) {
    $(focus).focus();
    if (at !== undefined && at !== null) $(focus).setSelectionRange?.(at, at);
  }
  drawOffer();
}
function go(to) {
  if (!PAGES.includes(to)) return;
  page = to;
  site = null;
  draw();
  $('page').scrollTop = 0;
  if (to === 'news' && !data.news) post('data', { name: 'news' });
  if (to === 'scan') post('drives');
  if (to === 'holes') {
    if (!data.holes) post('data', { name: 'holes' });
    if (!state.health?.checks) look();
  }
}
function look() { checking = true; draw(); post('health'); }

// ---- Pages ----
// The logo with a ring that says how things are. It goes around during a scan.
const ring = busy => el('div', { className: 'ring' + (busy ? ' busy' : '') }, el('img', { src: 'logo.png', alt: '' }));

const DRAW = {
  home() {
    const wrong = problems();
    const last = state.last?.time;
    const [tone, sign, title, note] = !state.guard ? ['warn', 'warn', 'off', 'offNote'] : wrong ? ['warn', 'warn', 'attention', 'attentionNote'] : !last ? ['warn', 'scan', 'neverScanned', 'neverNote'] : ['good', 'check', 'safe', 'safeNote'];
    const fact = (name, value, to, sign, tint) => el('button', { className: 'card', onclick: () => go(to) }, icon(sign, 'chip ' + tint), el('span', {}, t(name)), el('b', {}, value));
    const s = state.settings;
    const guard = (name, sign, on) => el('button', { className: 'row', onclick: () => go('settings') }, icon(sign, on ? 'good' : 'unknown'), el('div', { className: 'body' }, el('b', {}, t(name))), el('span', { className: 'tag' + (on ? ' good' : '') }, t(on ? 'isOn' : 'plan_off')));
    const address = el('input', { type: 'text', id: 'site', spellcheck: false, placeholder: 'https://', ariaLabel: t('checkSite'), value: site?.text || '' });
    const answer = site && (site.bad === undefined ? ['warn', t('siteWrong')] : site.bad ? ['bad', `${site.host} ${t('siteBad')}`] : ['good', `${site.host} ${t('siteFine')}`]);
    return [
      el('section', { className: 'card hero ' + tone }, ring(), el('div', {},
        el('span', { className: 'mark ' + tone }, icon(sign), t(state.guard ? 'watching' : 'notWatching')),
        el('h1', {}, t(title)), el('p', { className: 'note' }, t(note)),
        el('div', { className: 'acts' },
          !state.guard && button(t('turnOn'), () => post('set', { key: 'guard', value: true }), 'go'),
          state.guard && wrong > 0 && button(t('look'), () => go('holes'), 'go'),
          button(t('quick'), () => post('scan', { kind: 'quick' }), state.guard && !wrong ? 'go' : ''),
          button(t('full'), () => post('scan', { kind: 'full' }))))),
      state.release && card(),
      el('div', { className: 'facts' },
        fact('lastScan', ago(last), 'scan', 'scan', 'info'), fact('definitions', ago(state.definitions.time), 'update', 'update', 'good'),
        fact('openHoles', state.health?.checks ? wrong ? `${wrong} ${t('items')}` : t('none') : t('never'), 'holes', 'holes', wrong ? 'warn' : 'good'), fact('inQuarantine', state.quarantine.length || t('none'), 'quarantine', 'quarantine', 'info')),
      el('section', { className: 'card site' }, el('b', {}, t('checkSite')), el('p', { className: 'note' }, t('checkSiteNote')),
        el('form', { className: 'line', onsubmit: e => { e.preventDefault(); askSite(address.value); } }, address, button(t('check'), () => {})),
        answer && el('p', { className: 'answer ' + answer[0], role: 'status' }, answer[1])),
      el('h2', {}, t('byItself')),
      el('section', { className: 'card rows' }, guard('b_files', 'load', state.guard), guard('b_drives', 'external', state.guard && s.drives !== 'off'), guard('b_plan', 'scan', state.guard && s.plan !== 'off'), guard('b_sites', 'holes', s.browser)),
    ];
  },

  scan() {
    if (scan && !scan.ended) {
      return [el('h1', { style: 'margin-bottom:16px' }, `${t('scanning')}: ${what(scan)}`), el('section', { className: 'card work' }, ring(true), el('div', { className: 'body' },
        el('span', { className: 'note' }, t('checkedFiles')), el('div', { className: 'big' }, `${number(scan.files)} ${t('files')}`),
        el('div', { className: 'bar' }, el('i')), el('p', { className: 'where' }, '\u200e' + scan.current),
        el('div', { style: 'margin-top:16px' }, button(t('stop'), () => post('stop'))))), results()];
    }
    const pick = el('section', { className: 'card pick' }, button(t('file'), () => post('scan', { kind: 'file' })), button(t('folder'), () => post('scan', { kind: 'folder' })), el('span', { className: 'note' }, t('drop')));
    const choose = (name, sign) => el('button', { className: 'card', onclick: () => post('scan', { kind: name }) }, icon(sign), el('span', {}, el('b', {}, t(name)), el('span', { className: 'note' }, t(name + 'Note'))));
    const kinds = [el('div', { className: 'kinds' }, choose('quick', 'scan'), choose('full', 'full')), drivesList(), pick];
    if (!scan) return [el('h1', { style: 'margin-bottom:16px' }, t('scan')), ...kinds, state.last?.time && el('p', { className: 'note', style: 'margin-top:14px' }, `${t('lastScan')}: ${t(state.last.kind)}, ${ago(state.last.time)}, ${number(state.last.files)} ${t('files')}`)];
    const found = scan.findings.length;
    return [
      el('section', { className: 'card hero ' + (found ? 'bad' : scan.stopped ? 'warn' : 'good'), style: 'margin-bottom:14px' }, ring(), el('div', {},
        el('span', { className: 'mark ' + (found ? 'bad' : scan.stopped ? 'warn' : 'good') }, icon(found || scan.stopped ? 'warn' : 'check'), what(scan)),
        el('h1', {}, found ? `${t('foundCount')} ${found} ${t('items')}` : t(scan.stopped ? 'stopped' : 'clean')),
        el('p', { className: 'note' }, `${t('checkedFiles')} ${number(scan.files)} ${t('files')} · ${scan.seconds} ${t('seconds')}`, scan.skipped ? ` · ${number(scan.skipped)} ${t('files')} ${t('skipped')}` : ''),
        scan.findings.filter(open).length > 1 && el('div', { className: 'acts' }, button(t('takeAll'), () => scan.findings.filter(open).forEach(finding => take(finding)), 'go')))),
      results(), el('h2', {}, t('again')), ...kinds,
    ];
  },

  quarantine() {
    return [
      el('div', { className: 'head' }, el('div', {}, el('h1', {}, t('quarantine')), el('p', { className: 'note' }, t('quarantineNote')))),
      el('section', { className: 'card rows' }, state.quarantine.length ? [...state.quarantine].reverse().map(q => el('div', { className: 'row' }, icon('quarantine', 'bad'),
        el('div', { className: 'body' }, el('b', {}, base(q.path)), el('p', { className: 'note' }, `${q.name} · ${ago(q.time)}`), el('p', { className: 'note' }, q.path)),
        el('div', { className: 'acts' }, sure(t('restore'), () => post('restore', { id: q.id })), sure(t('erase'), () => post('erase', { id: q.id }))))) : el('p', { className: 'empty' }, t('emptyQuarantine'))),
    ];
  },

  history() {
    const sorts = { '': () => true, found: e => ['found', 'quarantined', 'restored', 'deleted'].includes(e.what), scans: e => e.what === 'scan', news: e => ['definitions', 'app'].includes(e.what) };
    const all = [...state.history].reverse(), shownEvents = all.filter(sorts[sort]);
    const choose = name => el('button', { ariaPressed: sort === name, onclick: () => { sort = name; events = 40; draw(); } }, `${t(name ? 'f_' + name : 'all')} ${number(all.filter(sorts[name]).length)}`);
    const count = what => all.filter(e => e.what === what).length;
    return [
      el('div', { className: 'head' }, el('div', {}, el('h1', {}, t('history')), el('p', { className: 'note' }, t('historyNote'))), all.length ? sure(t('forget'), () => post('forget')) : null),
      el('div', { className: 'counts', style: 'margin:0 auto 14px' }, [['scan', 'n_scans'], ['found', 'n_found'], ['quarantined', 'n_taken'], ['deleted', 'n_deleted']].map(([what, name]) => el('div', { className: 'card' }, el('b', {}, number(count(what))), el('span', {}, t(name))))),
      el('div', { className: 'tabs' }, Object.keys(sorts).map(choose)),
      el('section', { className: 'card rows' }, shownEvents.length ? shownEvents.slice(0, events).map(historyRow) : el('p', { className: 'empty' }, t('noHistory'))),
      shownEvents.length > events && el('p', { style: 'margin-top:14px;text-align:center' }, button(t('more'), () => { events += 100; draw(); })),
    ];
  },

  holes() {
    const choose = (name, text) => el('button', { ariaPressed: tab === name, onclick: () => { tab = name; draw(); } }, text);
    const top = [el('div', { className: 'head' }, el('h1', {}, t('holes')), tab === 'mine' && button(t(checking ? 'checking' : 'recheck'), look, '', { disabled: checking })), el('div', { className: 'tabs' }, choose('mine', t('mine')), choose('world', t('world')))];
    return [...top, ...(tab === 'mine' ? mine() : world())];
  },

  news() {
    const list = (data.news || []).filter(n => !newsLang || n.lang === newsLang);
    const choose = (lang, text) => el('button', { ariaPressed: newsLang === lang, onclick: () => { newsLang = lang; draw(); } }, text);
    return [
      el('div', { className: 'head' }, el('div', {}, el('h1', {}, t('news')), el('p', { className: 'note' }, t('newsNote')))),
      el('div', { className: 'tabs' }, choose('', t('all')), choose('th', t('thaiNews')), choose('en', t('worldNews'))),
      el('section', { className: 'card rows' }, list.length ? list.map(n => el('button', { className: 'row', title: n.url, onclick: () => post('open', { url: n.url }) }, el('div', { className: 'body' }, el('b', { lang: n.lang }, n.title), el('span', { className: 'note' }, `${n.source} · ${ago(n.time)}`)), icon('link', 'unknown'))) : el('p', { className: 'empty' }, t('noNews'))),
    ];
  },

  update() {
    const c = state.definitions.counts;
    const count = (name, value) => el('div', {}, el('b', {}, number(value)), el('span', {}, t(name)));
    return [
      el('h1', { style: 'margin-bottom:16px' }, t('update')),
      state.release ? card(true) : el('section', { className: 'card pad' }, el('div', { className: 'head', style: 'margin:0' }, el('div', {}, el('b', {}, `${t('appVersion')} ${state.version}`), el('p', { className: 'note' }, t('upToDate'))), button(t(busy === 'app' ? 'checking' : 'checkNow'), () => { busy = 'app'; draw(); post('checkUpdate'); }, '', { disabled: busy === 'app' }))),
      el('section', { className: 'card pad', style: 'margin-top:14px' },
        el('div', { className: 'head', style: 'margin:0' }, el('div', {}, el('b', {}, `${t('definitions')} ${state.definitions.version}`), el('p', { className: 'note' }, `${ago(state.definitions.time)} · ${t('defsNote')}`)), button(t(busy === 'defs' ? 'checking' : 'updateDefs'), () => { busy = 'defs'; draw(); post('definitions'); }, '', { disabled: busy === 'defs' })),
        el('div', { className: 'counts' }, count('n_hashes', (c.sha256 || 0) + (c.sha1 || 0) + (c.md5 || 0)), count('n_sites', c.sites), count('n_holes', c.holes), count('n_rules', c.rules))),
    ];
  },

  settings() {
    const s = state.settings;
    const row = (name, control) => el('label', { className: 'row' }, el('div', { className: 'body' }, el('b', {}, t(name)), TEXT[name + '_n'] && el('p', { className: 'note' }, t(name + '_n'))), control);
    const flip = key => el('input', { type: 'checkbox', className: 'switch', id: 'set-' + key, checked: s[key], onchange: e => post('set', { key, value: e.target.checked }) });
    const choose = (key, options) => el('select', { id: 'set-' + key, onchange: e => post('set', { key, value: e.target.value }) }, ...options.map(([value, text]) => el('option', { value, selected: s[key] === value }, text)));
    const places = key => el('div', { className: 'row', style: 'align-items:flex-start' }, el('div', { className: 'body' }, el('b', {}, t('s_' + key)), el('p', { className: 'note' }, t(`s_${key}_n`)),
      s[key].map(path => el('p', { className: 'place' }, el('span', {}, path), el('button', { ariaLabel: `${t('remove')} ${path}`, title: t('remove'), onclick: () => post('set', { key, value: s[key].filter(p => p !== path) }) }, icon('x'))))), button(t('addFolder'), () => post('add', { key }), 'small'));
    return [
      el('h1', { style: 'margin-bottom:16px' }, t('settings')),
      el('h2', { style: 'margin-top:0' }, t('g_protect')),
      el('section', { className: 'card rows' }, row('s_guard', flip('guard')), row('s_auto', flip('auto')), row('s_browser', flip('browser'))),
      el('h2', {}, t('g_drives')),
      el('section', { className: 'card rows' }, row('s_drives', choose('drives', ['scan', 'ask', 'off'].map(v => [v, t('drives_' + v)])))),
      el('h2', {}, t('g_plan')),
      el('section', { className: 'card rows' }, row('s_plan', choose('plan', ['off', 'day', 'week'].map(v => [v, t('plan_' + v)]))), s.plan !== 'off' && row('s_plan_kind', choose('plan_kind', [['quick', t('quick')], ['full', t('full')]]))),
      el('h2', {}, t('g_places')),
      el('section', { className: 'card rows' }, places('watched'), places('excluded'),
        s.trusted.length > 0 && el('div', { className: 'row' }, el('div', { className: 'body' }, el('b', {}, t('s_trusted')), el('p', { className: 'note' }, `${s.trusted.length} ${t('items')}`)), sure(t('forget'), () => post('set', { key: 'trusted', value: [] })))),
      el('h2', {}, t('g_app')),
      el('section', { className: 'card rows' }, row('s_quiet', flip('quiet')), row('s_updates', flip('updates')), row('s_lang', choose('lang', [['th', 'ไทย'], ['en', 'English']])), row('s_theme', choose('theme', [['auto', t('auto')], ['light', t('light')], ['dark', t('dark')]]))),
      el('p', { className: 'note', style: 'margin-top:18px' }, t('about')), el('p', { className: 'note', style: 'margin-top:6px' }, `IngUn Antivirus ${state.version}`),
    ];
  },
};

// ---- Drives ----
const what = s => s.kind === 'drive' ? `${t('drive')} ${s.place}` : t(s.kind);
const space = bytes => bytes >= 1e12 ? `${(bytes / 1099511627776).toFixed(1)} TB` : bytes >= 1e9 ? `${Math.round(bytes / 1073741824)} GB` : `${Math.round(bytes / 1048576)} MB`;
function drivesList() {
  if (!drives) return null;
  const signs = { disk: 'disk', external: 'external', disc: 'disc', image: 'disc', network: 'network' };
  return [el('h2', {}, t('drives')), el('section', { className: 'card rows' }, drives.map(({ drive: d, visit: v }) => el('div', { className: 'row' }, icon(signs[d.kind], d.kind === 'external' ? 'visitor' : 'unknown'),
    el('div', { className: 'body' }, el('b', {}, d.name, ' ', d.kind !== 'disk' && el('span', { className: 'tag' }, t('d_' + d.kind))),
      d.size > 0 && el('div', { className: 'full', style: `--p:${Math.round((d.size - d.free) / d.size * 100)}%` }, el('i')),
      el('p', { className: 'note' }, d.size > 0 && `${t('free')} ${space(d.free)} / ${space(d.size)} · `, v ? `${t('lastScan')} ${ago(v.time)} · ${v.found ? `${t('foundCount')} ${v.found} ${t('items')}` : t('clean')}` : t('driveNever'))),
    button(t('scanDrive'), () => post('scanDrive', { path: d.path }), 'small', { ariaLabel: `${t('scanDrive')} ${d.name}` }))))];
}

// ---- History ----
function historyRow(e) {
  const more = e.more, bad = e.what === 'found' || e.what === 'scan' && e.path !== '0';
  const sign = { scan: 'scan', found: 'warn', quarantined: 'quarantine', restored: 'folder', deleted: 'x', definitions: 'update', app: 'load' }[e.what] || 'file';
  const say = e.what === 'scan' ? [t(more?.stopped ? 'stopped' : e.path === '0' ? 'clean' : 'foundCount') + (e.path === '0' ? '' : ` ${e.path} ${t('items')}`), more && `${t('checkedFiles')} ${number(more.files)} ${t('files')}`, more && `${number(more.seconds)} ${t('seconds')}`] : [e.text, base(e.path)];
  return el('div', { className: 'row' }, icon(sign, bad ? 'bad' : 'unknown'), el('div', { className: 'body' },
    el('b', {}, e.what === 'scan' ? what({ kind: e.text, place: more?.place }) : t('h_' + e.what)), el('p', { className: 'note' }, say.filter(Boolean).join(' · ')), e.what !== 'scan' && e.path && base(e.path) !== e.path && el('p', { className: 'note' }, e.path),
    more?.findings?.length ? el('details', {}, el('summary', {}, t('look')), el('ul', {}, more.findings.map(f => el('li', {}, `${f.name} · ${f.path}`)))) : null),
  e.what === 'found' && e.path && button(t('recheckFile'), () => post('scanDrive', { path: e.path }), 'small'),
  el('span', { className: 'note', title: new Date(e.time * 1000).toLocaleString(thai() ? 'th' : 'en') }, ago(e.time)));
}

// ---- Scan results ----
const open = finding => finding.level === 'threat' && !handled.has(finding.path);
function take(finding) { handled.set(finding.path, 'busy'); draw(); post('take', { finding }); }
function results() {
  if (!scan.findings.length) return null;
  return el('section', { className: 'card rows', style: 'margin-top:14px' }, scan.findings.map(finding => {
    const now = handled.get(finding.path), bad = finding.level === 'threat';
    return el('div', { className: 'row' }, icon('warn', bad ? 'bad' : 'warn'),
      el('div', { className: 'body' }, el('b', {}, base(finding.path), ' ', el('span', { className: 'tag ' + (bad ? 'bad' : 'warn') }, t(finding.level))), el('p', { className: 'note' }, finding.name, finding.inside ? ` · ${t('inside')} ${finding.inside}` : ''), el('p', { className: 'note' }, finding.path), now === 'failed' && el('p', { className: 'answer bad' }, t('takeFailed'))),
      el('div', { className: 'acts' }, now === 'taken' ? el('span', { className: 'tag good' }, t('taken')) : now === 'trusted' ? el('span', { className: 'tag' }, t('trust')) : [
        button(t('take'), () => take(finding), 'small ' + (bad ? 'go' : ''), { disabled: now === 'busy' }),
        button(t('trust'), () => { handled.set(finding.path, 'trusted'); post('trust', { sha256: finding.sha256 }); draw(); }, 'small'),
        button(t('show'), () => post('reveal', { path: finding.path }), 'small')]));
  }));
}

function askSite(text) {
  let host = '';
  try { host = new URL(/^\w+:\/\//.test(text.trim()) ? text.trim() : 'https://' + text.trim()).hostname; } catch { /* not an address */ }
  site = { text };
  if (host.includes('.')) post('site', { host }); else draw();
}

// ---- Vulnerabilities ----
const cves = holes => el('details', {}, el('summary', {}, `${holes.length} CVE`), el('ul', {}, holes.map(h => el('li', {}, `${h.cve} ${h.title || ''}`))));
function mine() {
  const h = state.health;
  if (!h?.checks) return [el('section', { className: 'card' }, el('p', { className: 'empty' }, t(checking ? 'checking' : 'notChecked')))];
  const signs = { ok: ['check', 'good'], warn: ['warn', 'warn'], bad: ['warn', 'bad'], unknown: ['holes', 'unknown'] };
  const checks = [...h.checks].sort((a, b) => ['bad', 'warn', 'unknown', 'ok'].indexOf(a.state) - ['bad', 'warn', 'unknown', 'ok'].indexOf(b.state));
  return [
    el('h2', { style: 'margin-top:0' }, t('programs')),
    el('section', { className: 'card rows' }, h.programs.length ? h.programs.map(p => el('div', { className: 'row' }, icon(p.holes.length ? 'warn' : 'check', p.holes.length ? 'bad' : 'good'),
      el('div', { className: 'body' }, el('b', {}, `${p.name} ${p.version}`), el('p', { className: 'note' }, p.holes.length ? `${t('updateTo')} ${p.fixed} ${t('orLater')}` : t('noHoles')), p.holes.length ? cves(p.holes) : null),
      p.holes.length ? button(t('getUpdate'), () => post('open', { url: p.url }), 'small go') : null)) : el('p', { className: 'empty' }, t('noPrograms'))),
    el('h2', {}, `${t('system')} · ${h.system.name} ${h.system.version}`),
    el('section', { className: 'card rows' }, checks.map(c => el('div', { className: 'row' }, icon(...signs[c.state]),
      el('div', { className: 'body' }, el('b', {}, t('c_' + c.id)), ['bad', 'warn'].includes(c.state) ? el('p', { className: 'note' }, t(`c_${c.id}_bad`)) : c.state === 'unknown' ? el('p', { className: 'note' }, t('unknown')) : null, c.id === 'system' && h.system.holes.length ? cves(h.system.holes) : null),
      c.fix && ['bad', 'warn'].includes(c.state) ? button(t('open'), () => post('open', { url: c.fix }), 'small') : null))),
    el('p', { className: 'note', style: 'margin-top:12px' }, ago(h.time)),
  ];
}
const KINDS = ['command', 'sql', 'access', 'path', 'memory', 'web', 'data', 'other'];
function world() {
  const all = data.holes || [];
  const asked = words.toLowerCase().split(/\s+/).filter(Boolean);
  const found = all.filter(h => (!kind || h[5] === kind) && asked.every(w => `${h[0]} ${h[1]} ${h[2]} ${h[3]}`.toLowerCase().includes(w)));
  const choose = (name, text) => el('button', { ariaPressed: kind === name, onclick: () => { kind = name; shown = 60; draw(); } }, text);
  return [
    el('div', { className: 'tabs' }, choose('', `${t('all')} ${number(all.length)}`), KINDS.map(k => choose(k, t('k_' + k)))),
    el('form', { className: 'line', style: 'margin:0 auto 14px', onsubmit: e => e.preventDefault() }, el('input', { type: 'text', id: 'words', value: words, placeholder: t('find'), ariaLabel: t('find'), spellcheck: false, oninput: e => { words = e.target.value; shown = 60; draw(); } })),
    el('section', { className: 'card rows' }, found.length ? found.slice(0, shown).map(([cve, vendor, product, title, date, k, ransom]) => el('button', { className: 'row', onclick: () => post('open', { url: 'https://nvd.nist.gov/vuln/detail/' + cve }) },
      el('div', { className: 'body' }, el('b', { lang: 'en' }, title), el('span', { className: 'note' }, `${cve} · ${vendor} ${product} · ${day(Date.parse(date) / 1000)}`)), ransom ? el('span', { className: 'tag bad' }, t('ransomware')) : null, el('span', { className: 'tag' }, t('k_' + k)))) : el('p', { className: 'empty' }, t('nothing'))),
    found.length > shown && el('p', { style: 'margin-top:14px;text-align:center' }, button(t('more'), () => { shown += 100; draw(); })),
    el('p', { className: 'note', style: 'margin-top:12px' }, t('source')),
  ];
}

// ---- A new version ----
function card(whole) {
  const r = state.release, notes = r.notes?.[thai() ? 'th' : 'en'] || [];
  const act = updating === 'loading' ? [el('div', { className: 'bar sure', style: `--p:${percent}%` }, el('i')), el('p', { role: 'status' }, `${t('loading')} ${percent}%`)] : [];
  return el('section', { className: 'card release', style: whole ? '' : 'margin-top:14px' },
    el('div', { className: 'top' }, el('img', { src: 'logo.png', alt: '' }), el('div', {}, el('p', {}, r.urgent ? t('urgent') : t('newVersion')), el('h1', {}, `IngUn Antivirus ${r.version}`), el('p', {}, `${t('appVersion')} ${state.version} → ${r.version}`))),
    whole && notes.length ? el('div', { className: 'notes' }, notes.map(n => [el('b', {}, n.title), el('ul', {}, n.items.map(i => el('li', {}, i)))]).flat()) : null, ...act,
    el('div', { className: 'acts', style: 'display:flex;gap:10px;margin-top:14px' }, button(updating === 'loading' ? t('view') : r.ready ? t('installNow') : `${t('update_now')} (${size(r.size)})`, () => { if (!r.ready && !updating) startLoading(); openOffer(); }), !whole && button(t('changes'), openOffer)));
}

// The window about a new version, which works like that of IngUn Explorer: what it brings, its download, and the
// question whether to install it.
const size = bytes => `${(bytes / 1048576).toFixed(1)} MB`;
let offering = false;
let loaded = 0;
let problem = '';
let before = null;          // what had the keyboard before the window opened
function startLoading() { updating = 'loading'; percent = loaded = 0; problem = ''; post('loadUpdate'); }
function openOffer() {
  if (!state.release) return;
  if (!offering) before = document.activeElement;
  offering = true;
  if (!state.release.seen) { state.release.seen = true; post('seenUpdate', { version: state.release.version }); }
  draw();
  $('offer').focus();
}
function closeOffer() {
  offering = false;
  draw();
  (before?.isConnected ? before : $('page')).focus();
}
function drawOffer() {
  const r = state?.release;
  if (!r) offering = false;
  $('veil').hidden = !offering;
  if (!offering) return;
  const old = $('offer').querySelector('.notes')?.scrollTop || 0;
  const focus = $('offer').contains(document.activeElement) ? document.activeElement.textContent : null;
  const notes = r.notes?.[thai() ? 'th' : 'en'] || [];
  const busy = updating === 'loading', installing = updating === 'installing';
  const title = busy ? 'o_loading' : installing ? 'o_installing' : r.ready ? 'o_ready' : 'o_found';
  $('offer').replaceChildren(
    ...[el('div', { className: 'sign' + (r.ready ? ' good' : '') }, icon(r.ready ? 'check' : 'load')),
      el('h1', { id: 'offer-title' }, t(title).replace('{0}', r.version)),
      el('p', { className: 'note yours' }, `${t('yours')} ${state.version}`),
      r.urgent && el('span', { className: 'tag bad urgent' }, t('urgent')),
      el('h2', {}, t('changes')),
      el('div', { className: 'notes', tabIndex: 0 }, notes.length ? notes.map(n => [el('b', {}, n.title), el('ul', {}, n.items.map(i => el('li', {}, i)))]).flat() : t('noNotes')),
      busy && el('div', { className: 'bar sure', style: `--p:${percent}%` }, el('i')),
      busy && el('div', { className: 'far', role: 'status' }, el('b', {}, `${percent}%`), el('span', { className: 'note' }, `${size(loaded)} / ${size(r.size)}`)),
      installing && el('div', { className: 'bar' }, el('i')),
      !busy && problem && el('p', { className: 'answer bad', role: 'alert' }, t(problem)),
      !busy && !installing && !problem && r.ready && el('div', { className: 'ask' }, el('b', {}, t('ask')), el('p', { className: 'note' }, t('askHint'))),
      !installing && el('div', { className: 'acts' }, busy ? [button(t('cancel'), () => post('cancelUpdate'), 'plain'), button(t('hide'), closeOffer)] : [
        button(t('later'), closeOffer, 'plain'),
        problem && button(t('page'), () => post('page')),
        r.ready ? button(t('installNow'), () => { updating = 'installing'; problem = ''; draw(); post('installUpdate'); }, 'go') : button(problem ? t('retry') : `${t('update_now')} (${size(r.size)})`, () => { startLoading(); draw(); }, 'go')])].filter(Boolean));
  $('offer').querySelector('.notes').scrollTop = old;
  // Drawing again must not lose the keyboard.
  if (focus !== null) ([...$('offer').querySelectorAll('button')].find(b => b.textContent === focus) || $('offer')).focus();
}
document.addEventListener('keydown', e => {
  if (!offering) return;
  if (e.key === 'Escape' && updating !== 'installing') closeOffer();
  if (e.key !== 'Tab') return;
  // The keyboard stays in the window while it is open.
  const all = [...$('offer').querySelectorAll('.notes, button')], at = all.indexOf(document.activeElement);
  e.preventDefault();
  all.at(e.shiftKey ? (at <= 0 ? -1 : at - 1) : (at + 1) % all.length)?.focus();
});

// ---- The small window ----
let alerts = [];
let leaving = 0;
function drawAlert() {
  const a = alerts[0];
  if (!a) return;
  const next = () => { alerts.shift(); if (alerts.length) drawAlert(); else post('close'); };
  const f = a.finding;
  if (a.what === 'drive') return drawDrive(a, next);
  const [good, title, text, to, act] = a.what === 'found'
    ? [!!a.id, a.id ? 'a_taken' : f.level === 'threat' ? 'a_threat' : 'a_suspicious', `${base(f.path)}${a.id ? ' ' + t('a_takenNote') : ''}\n${f.name}`, a.id ? 'quarantine' : 'scan', 'review']
    : a.what === 'update' ? [true, a.urgent ? 'a_urgent' : 'a_update', `${t('newVersion')} ${a.version} · ${(a.notes?.[thai() ? 'th' : 'en'] || []).flatMap(n => n.items).slice(0, 2).join(' · ')}`, 'update', 'updateNow']
    : [false, 'a_holes', `${t('a_holesNote')} ${a.programs.join(', ')}`, 'holes', 'review'];
  const review = () => {
    if (a.what === 'found' && !a.id) post('take', { finding: f }); else post('main', { page: to });
    if (a.what === 'found' && !a.id) next();
  };
  $('alert').hidden = false;
  $('alert').className = good ? 'good' : '';
  $('alert').replaceChildren(el('div', { className: 'top' }, el('img', { src: 'logo.png', alt: '' }), el('div', { style: 'min-width:0' }, el('h1', {}, t(title)), el('p', { className: 'note' }, text), alerts.length > 1 && el('p', { className: 'note' }, `+${alerts.length - 1}`))),
    el('div', { className: 'acts' }, a.what === 'found' && !a.id ? [button(t('trust'), () => { post('trust', { sha256: f.sha256 }); next(); }), button(t('take'), review, 'go')] : [button(t(a.what === 'update' ? 'later' : 'close'), next), button(t(act), review, 'go')]));
  // Good news goes away by itself. A question stays.
  clearTimeout(leaving);
  if (good) leaving = setTimeout(next, 15000);
}

// A drive that was plugged in, or a scan of the guard by its plan.
function drawDrive(a, next) {
  const left = a.found - a.taken, good = a.state === 'start' || a.state === 'done' && !a.found;
  const place = a.kind === 'drive' ? a.name : t(a.kind);
  const [title, text] = {
    start: ['a_driveStart', `${place}\n${t('a_driveStartNote')}`],
    ask: ['a_driveAsk', `${place}\n${t('a_driveAskNote')}`],
    done: [a.found ? 'a_driveBad' : 'a_driveClean', a.found ? `${place}: ${t('foundCount')} ${a.found} ${t('items')}${a.taken ? ` · ${t('taken')} ${a.taken}` : ''}${left ? ` · ${t('a_left')} ${left}` : ''}` : `${place}: ${t('checkedFiles')} ${number(a.files)} ${t('files')}`],
  }[a.state];
  $('alert').hidden = false;
  $('alert').className = good ? 'good' : '';
  $('alert').replaceChildren(el('div', { className: 'top' }, el('img', { src: 'logo.png', alt: '' }), el('div', { style: 'min-width:0' }, el('h1', {}, t(title)), el('p', { className: 'note', style: 'white-space:pre-line' }, text))),
    el('div', { className: 'acts' }, a.state === 'start' ? [button(t('stop'), () => { post('stopDrive'); next(); }), button(t('close'), next, 'go')]
      : a.state === 'ask' ? [button(t('later'), next), button(t('scanNow'), () => post('main', { path: a.path }), 'go')]
        : [button(t('close'), next), a.found > 0 && button(t('review'), () => post('main', { page: 'history' }), 'go')].filter(Boolean)));
  clearTimeout(leaving);
  if (good) leaving = setTimeout(next, a.state === 'start' ? 8000 : 12000);
}

// ---- Messages from the app ----
function receive(m) {
  switch (m.type) {
    case 'state':
      state = m.state;
      if (m.small) document.body.classList.add('small');
      break;
    case 'alerts':
      // What became of a drive takes the place of the news that its scan began.
      if (m.alerts.some(a => a.what === 'drive' && a.state === 'done')) alerts = alerts.filter(a => a.state !== 'start');
      alerts.push(...m.alerts);
      break;
    case 'drives':
      drives = m.drives;
      if (page !== 'scan') return;
      break;
    case 'page':
      go(m.page);
      if (m.page === 'update' && state.release) openOffer();
      return;
    case 'scan':
      if (!scan || scan.ended) handled = new Map();
      scan = m;
      if (page !== 'scan') return;
      break;
    case 'taken':
      handled.set(m.path, m.ok ? 'taken' : 'failed');
      break;
    case 'done': if (!m.ok) toast(t('failed')); return;
    case 'drag': $('drop').textContent = t('dropHere'); $('drop').hidden = !m.on; return;
    case 'data': data[m.name] = m.data; break;
    case 'health': checking = false; state.health = m.health; break;
    case 'site': site = { ...site, host: m.host, bad: m.bad }; break;
    case 'definitions': busy = ''; data = {}; if (page === 'news' || page === 'holes') go(page); toast(t({ new: 'defsNew', same: 'defsSame', failed: 'checkFailed' }[m.result])); break;
    case 'updateChecked':
      busy = '';
      if (m.result === 'new') { if (m.state) state = m.state; return openOffer(); }
      toast(t(m.result === 'same' ? 'upToDate' : 'checkFailed'));
      break;
    case 'offer':
      state = m.state;
      // By itself the window opens once for each version, and again while a loaded one waits.
      if (!m.quiet && state.release && !updating && (!state.release.seen || state.release.ready)) return openOffer();
      break;
    case 'arrived': toast(`${t('arrived')} ${m.version}`); return;
    case 'updateProgress':
      percent = m.percent;
      loaded = m.bytes;
      if (!offering || !$('offer').querySelector('.far')) break;
      // Only the numbers change, so that reading the notes is not disturbed.
      $('offer').querySelector('.bar').style.setProperty('--p', `${percent}%`);
      $('offer').querySelector('.far b').textContent = `${percent}%`;
      $('offer').querySelector('.far span').textContent = `${size(loaded)} / ${size(state.release.size)}`;
      return;
    case 'updateLoaded':
      updating = '';
      problem = m.ok || m.why === 'cancelled' ? '' : { damaged: 'damaged', start: 'noStart' }[m.why] || 'loadFailed';
      if (m.ok && state.release) state.release.ready = true;
      // Done in the background, it asks again by itself.
      if (m.why !== 'cancelled') return openOffer();
      break;
  }
  draw();
}
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', draw);
document.addEventListener('contextmenu', e => { if (!e.target.closest('input')) e.preventDefault(); });
if (window.ipc) post('ready');
