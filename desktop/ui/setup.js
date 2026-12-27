'use strict';
// Draws the installer. The app does the work and tells how far it is.

const $ = id => document.getElementById(id);
const post = (c, more) => window.ipc.postMessage(JSON.stringify({ c, ...more }));
const thai = /^th/i.test(navigator.language);
const TEXT = {
  lead: ['โปรแกรมป้องกันไวรัสที่เบา ใช้ง่าย และทำงานเงียบ ๆ อยู่เบื้องหลัง', 'A light antivirus that is easy to use and stays quietly in the background.'],
  readyInfo: ['ติดตั้งเรียบร้อย เครื่องของคุณมี IngUn Antivirus ช่วยดูแลแล้ว', 'All set. IngUn Antivirus now helps to look after your computer.'],
  scan: ['สแกนฉับไว', 'Fast scans'], scanInfo: ['ตรวจทั้งเครื่อง หรือลากไฟล์มาวางเพื่อตรวจ', 'Check the whole computer, or drop a file to check it.'],
  guard: ['เฝ้าระวังไฟล์ใหม่', 'Watches new files'], guardInfo: ['พบภัยคุกคามเมื่อไร ย้ายไปกักกันทันที', 'A threat goes to quarantine as soon as it arrives.'],
  holes: ['ช่องโหว่และอัปเดต', 'Vulnerabilities and updates'], holesInfo: ['บอกว่าโปรแกรมไหนกำลังถูกโจมตีและควรอัปเดต', 'Shows which programs are under attack and need an update.'],
  web: ['ทำงานกับ IngUn Browser', 'Works with IngUn Browser'], webInfo: ['กั้นเว็บอันตรายและตรวจไฟล์ที่ดาวน์โหลด', 'Stops dangerous sites and checks downloads.'],
  install: ['ติดตั้ง', 'Install'], update: ['อัปเดต', 'Update'], options: ['ตัวเลือก', 'Options'], back: ['กลับ', 'Back'], where: ['ติดตั้งไว้ที่', 'Install in'], change: ['เปลี่ยน', 'Change'],
  shortcut: ['วางทางลัดไว้บนเดสก์ท็อป', 'Put a shortcut on the desktop'], everyone: ['ติดตั้งให้ทุกคนที่ใช้เครื่องนี้', 'Install for everyone who uses this computer'],
  asking: ['กดอนุญาตในหน้าต่างของระบบ ครั้งเดียวเท่านั้น', 'Please allow it in the window of the system. It asks only once.'], once: ['ระบบจะถามสิทธิ์ผู้ดูแลครั้งเดียว เพื่อให้กักกันและลบไฟล์อันตรายได้ทุกโฟลเดอร์', 'The system asks for administrator rights once, so that threats in every folder can be removed.'],
  installing: ['กำลังติดตั้ง…', 'Installing…'], updating: ['กำลังอัปเดต…', 'Updating…'], ready: ['พร้อมใช้งานแล้ว', 'Ready to use'], launch: ['เปิด IngUn Antivirus', 'Open IngUn Antivirus'], close: ['ปิด', 'Close'], minimize: ['ย่อหน้าต่าง', 'Minimize'], retry: ['ลองอีกครั้ง', 'Try again'],
  failed: ['ติดตั้งไม่สำเร็จ', 'The installation did not finish'],
  blocked: ['macOS ไม่ให้แทนที่แอปเดิม กรุณาอนุญาต IngUn Antivirus ใน การตั้งค่าระบบ › ความเป็นส่วนตัวและความปลอดภัย › การจัดการแอป แล้วลองอีกครั้ง', 'macOS did not let the old copy be replaced. Allow IngUn Antivirus in System Settings › Privacy & Security › App Management, then try again.'],
  clean: ['ปลอดภัย', 'Clean'], threat: ['อันตราย', 'Threat'], stopped: ['หยุดภัยคุกคามแล้ว', 'Threat stopped'], taken: ['invoice.pdf.exe ย้ายไปกักกันแล้ว', 'invoice.pdf.exe is in quarantine'],
  old: ['มีช่องโหว่', 'At risk'], fresh: ['อัปเดตแล้ว', 'Updated'], site: ['เว็บนี้อันตราย', 'This site is dangerous'], siteInfo: ['IngUn Browser หยุดไว้ก่อนเปิด', 'IngUn Browser stopped it before it opened'], leave: ['ออกจากเว็บนี้', 'Leave this site'],
  f1: ['รูปทริปทะเล.jpg', 'Beach trip.jpg'], f2: ['งบประมาณ.xlsx', 'Budget.xlsx'], f4: ['แผนเที่ยว.docx', 'Travel plan.docx'], f5: ['เพลงโปรด.mp3', 'Favourite song.mp3'],
};
const t = key => TEXT[key]?.[thai ? 0 : 1] ?? key;
const FEATURES = ['scan', 'guard', 'holes', 'web'];

let start = null;
let step = 'welcome';       // "options", "working", "done" or "failed"
let scene = 0;
let percent = 0;
let why = '';
let choice = { folder: '', shortcut: true, everyone: false };

function el(name, props = {}, ...children) {
  const node = document.createElement(name);
  for (const [key, value] of Object.entries(props)) if (key === 'style') node.setAttribute(key, value); else node[key] = value;
  node.append(...children.flat(2).filter(c => c !== null && c !== undefined && c !== false));
  return node;
}
function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('class', 'i');
  svg.setAttribute('aria-hidden', 'true');
  svg.append(document.createElementNS('http://www.w3.org/2000/svg', 'use'));
  svg.firstChild.setAttribute('href', '#' + name);
  return svg;
}
const button = (text, look, run) => el('button', { className: look, onclick: run }, text);
const logo = () => el('img', { src: 'logo.png', alt: '' });

// ---- The right half: a small copy of the app at work ----
const line = (sign, name, look, ...more) => el('div', { className: 'line ' + (look || '') }, icon(sign), el('span', {}, name), ...more);
const tag = (kind, text, time) => el('span', { className: 'tag ' + kind, style: `--t:${time}s` }, text);
const SCENES = {
  scan: () => [
    ['f1', 'f2', null, 'f4', 'f5'].map((f, i) => {
      const row = line('file', f ? t(f) : 'invoice.pdf.exe', f ? '' : 'found', tag(f ? 'good' : 'bad', t(f ? 'clean' : 'threat'), 0.6 + i * 0.5));
      row.style.setProperty('--t', `${0.6 + i * 0.5}s`);
      return row;
    }), el('div', { className: 'sweep' })],
  guard: () => [el('div', { className: 'ring' }), el('div', { className: 'ring' }), el('img', { className: 'shield', src: 'logo.png', alt: '' }), el('div', { className: 'alert' }, logo(), el('div', {}, el('b', {}, t('stopped')), el('span', {}, t('taken'))))],
  holes: () => [['Google Chrome', 1.2], ['Microsoft Edge', 0], ['7-Zip', 2], ['VLC media player', 0], ['WinRAR', 2.8]].map(([name, time]) => line(time ? 'warn' : 'check', name, '', time ? el('span', { className: 'swap' }, tag('bad', t('old'), time), tag('good', t('fresh'), time + 0.25)) : tag('good', t('clean'), 0))),
  web: () => [el('div', { className: 'address' }, icon('web'), 'free-prize.example'), el('div', { className: 'stop' }, icon('warn'), el('b', {}, t('site')), el('span', {}, t('siteInfo')), el('div', {}, el('em', {}, t('leave'))))],
};
let turning = 0;
function show(next) {
  scene = next;
  clearTimeout(turning);
  turning = setTimeout(() => show((scene + 1) % FEATURES.length), 5200);
  for (const [i, f] of document.querySelectorAll('.feature').entries()) f.setAttribute('aria-pressed', i === scene && step !== 'done');
  const name = FEATURES[scene];
  $('stage').replaceChildren(el('div', { className: 'pane' }, el('div', {}, logo(), t(name)), el('div', { className: 'scene' }, SCENES[name]())));
}

// ---- The left half ----
function features() {
  return FEATURES.map((name, i) => {
    const node = el('button', { className: 'feature', disabled: step === 'done', onclick: () => show(i) }, icon(name), el('div', {}, el('b', {}, t(name)), el('span', {}, t(name + 'Info'))));
    node.setAttribute('aria-pressed', i === scene && step !== 'done');
    return node;
  });
}
function options() {
  const check = key => el('label', {}, el('input', { type: 'checkbox', checked: choice[key], onchange: e => { choice[key] = e.target.checked; } }), t(key));
  return [
    el('b', {}, t('where')),
    el('div', { className: 'field' }, el('input', { id: 'folder', type: 'text', value: choice.folder, spellcheck: false, ariaLabel: t('where'), oninput: e => { choice.folder = e.target.value; } }), button(t('change'), 'quiet small', () => post('pick'))),
    check('shortcut'), check('everyone'),
  ];
}
function install() {
  step = 'working';
  percent = 0;
  // An update by the app itself keeps everything as it was chosen before.
  post('install', start.options && !start.auto ? choice : {});
  draw();
}
function go(next) { step = next; draw(); }
function foot() {
  const main = button(t(start.updating ? 'update' : 'install'), 'go', install);
  switch (step) {
    case 'welcome': return [main, start.options && button(t('options'), 'quiet', () => go('options')), !start.rights && el('p', { className: 'once' }, t('once'))];
    case 'options': return [main, button(t('back'), 'quiet', () => go('welcome'))];
    case 'working': return [el('div', { className: 'work' }, el('p', { role: 'status' }, t(start.updating ? 'updating' : 'installing'), el('span', { id: 'percent' }, `${percent}%`)), el('div', { className: 'bar' }, el('i', { id: 'bar', style: `width:${percent}%` })))];
    case 'done': return [button(t('launch'), 'go', () => post('launch')), button(t('close'), 'quiet', () => post('close'))];
    default: return [el('div', { className: 'why', role: 'alert' }, el('b', {}, t('failed')), el('p', { title: why }, why)), button(t('retry'), 'quiet', install)];
  }
}
function draw() {
  $('version').textContent = start.version;
  $('lead').textContent = t(step === 'done' ? 'readyInfo' : 'lead');
  $('middle').replaceChildren(...(step === 'options' ? options() : features()));
  $('foot').replaceChildren(...foot().filter(Boolean));
  $('foot').querySelector('.go')?.focus();
  if (start.system !== 'macos') {
    const corner = (sign, key, off) => { const b = el('button', { title: t(key), disabled: off, onclick: () => post(key) }, icon(sign)); b.setAttribute('aria-label', t(key)); return b; };
    $('corner').replaceChildren(corner('minus', 'minimize'), corner('x', 'close', step === 'working'));
  }
  if (step === 'done') {
    clearTimeout(turning);
    $('stage').replaceChildren(el('div', { className: 'ready' }, logo(), el('b', {}, t('ready'))));
  } else if (!$('stage').firstChild || $('stage').querySelector('.ready')) show(scene);
}

function receive(m) {
  switch (m.type) {
    case 'start':
      start = m;
      choice = { folder: m.folder, shortcut: true, everyone: m.everyone };
      document.documentElement.lang = thai ? 'th' : 'en';
      draw();
      if (m.auto) install();
      break;
    case 'folder': choice.folder = m.folder; draw(); break;
    case 'progress':
      percent = Math.max(percent, Math.min(100, m.percent));
      if (step === 'working') { $('percent').textContent = `${percent}%`; $('bar').style.width = `${percent}%`; }
      break;
    case 'asking': $('foot').querySelector('[role=status]')?.replaceChildren(t('asking')); break;
    case 'done': go('done'); if (start.auto) post('launch'); break;
    case 'failed': why = m.blocked ? t('blocked') : m.why; go('failed'); break;
  }
}
$('strip').addEventListener('mousedown', e => { if (e.button === 0) post('drag'); });
document.addEventListener('contextmenu', e => { if (!e.target.closest('input')) e.preventDefault(); });
if (window.ipc) post('ready');
