{
const $ = id => document.getElementById(id), root = document.documentElement, R = window.RELEASE;
const EN = {
  skip: "Skip to content", n3: "Latest exploits", n4: "Download", n5: "Guide", n6: "Knowledge base", n7: "Source",
  h1: "Guards your device without weighing it down",
  sub: "IngUn Antivirus is protection against viruses and malware that we are making light and easy to use, for Windows, Mac, Linux and Android.",
  cap: "Concept illustration, not the app itself",
  p0: "What the app does for you", p0b: "All of this is in the app. The user guide shows each part with pictures, step by step.",
  p1: "Light enough to leave on all day", p1b: "The guard works quietly without a window, and waits until a new file arrives before it checks.",
  p2: "Quick checks, plain answers", p2b: "It tells you what was found, how serious it is and which button to press next, with no technical terms to learn.",
  p6: "Thumb drives are checked when you plug them in", p6b: "External drives and memory cards too. It can also ask first, and scan by itself every day or every week.",
  p3: "Scans every site in IngUn Browser", p3b: "It stops before sites that pretend to be a bank, parcel service or authority, and checks what you download. Needs IngUn Browser 0.7 or later.",
  p7: "Careful with harmless files", p7b: "Only confirmed malware is quarantined by itself. When it is not certain it asks you, and it never deletes genuine files of the system.",
  p4: "Updates without leaving the app", p4b: "When a fix is ready, the app tells you and updates right there. No trip back to this website.",
  p5: "Keeps up with new threats", p5b: "The app gets new data on viruses, security holes and dangerous sites every 6 hours, with headlines from IT security news.",
  t0: "Know the threat before it knows you", t0b: "Choose a kind to see how it gets in, what to look for and what you can do today.",
  k1: "How it gets in", k2: "What to look for", k3: "Do this today",
  a0: "Security holes being used in real attacks", a0b: "This list comes from CISA, the US cybersecurity agency, and refreshes by itself. If you see something you use, update it now.", a1: "Loading the latest entries", a2: "See it at CISA", a3: "Search all entries in the knowledge base",
  b0: "Understand it, and check it", b1: "User guide", b1b: "Step by step, with pictures and exercises, for Windows, Mac, Linux and Android", b2: "Threat knowledge base", b2b: "Search viruses, malware and recently found security holes, updated from public sources", b3: "Check the source", b3b: "Where the app connects, what it keeps, and how to check it yourself on GitHub",
  d0: "Download IngUn Antivirus", d0b: "This page will be the only place for the installer. If you find a file called IngUn Antivirus anywhere else right now, do not open it: we have not released any version yet.",
  f0: "Try the other IngUn apps", f1: "Two folders side by side on one screen", f2: "Browse without the weight", f3: "Compress and lock files", f4: "Plays music and video. First version in development",
  dn: "One coffee buys this project a little more time...", db: "Donate with Buy Me a Coffee", top: "Back to top"
};
const { KINDS, CWE } = window.THREATS;

const nodes = [...document.querySelectorAll("[data-i]")], TH = {};
nodes.forEach(n => TH[n.dataset.i] = n.textContent);
const store = (k, v) => { try { if (v === undefined) return localStorage[k]; localStorage[k] = v } catch {} };
let lang = store("lang") || (/^th/i.test(navigator.language) || !navigator.language ? "th" : "en");
const L = (th, en) => lang === "th" ? th : en;
const make = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e };
const icon = k => {
  const ns = "http://www.w3.org/2000/svg", s = document.createElementNS(ns, "svg"), u = document.createElementNS(ns, "use");
  s.setAttribute("class", "i"); s.setAttribute("aria-hidden", "true"); u.setAttribute("href", "#i-" + k); s.append(u); return s;
};

// Hero belts
const FILES = [
  [["doc", "รายงานประจำปี.docx", "annual-report.docx"], ["image", "รูปครอบครัว.jpg", "family.jpg"], ["app", "ใบแจ้งหนี้.pdf.exe", "invoice.pdf.exe", 1], ["zip", "งานลูกค้า.zip", "client-work.zip"], ["doc", "ตารางเรียน.pdf", "timetable.pdf"], ["image", "แผนที่.png", "map.png"], ["app", "ตัวติดตั้งกล้อง.msi", "camera-setup.msi"], ["doc", "สูตรขนม.txt", "recipe.txt"], ["image", "ใบเสร็จ.png", "receipt.png"]],
  [["image", "ทะเลตรัง.jpg", "beach.jpg"], ["doc", "งบเดือนนี้.xlsx", "budget.xlsx"], ["zip", "ฟอนต์ไทย.zip", "fonts.zip"], ["app", "เกมฟรี_แคร็ก.exe", "free-game_crack.exe", 1], ["doc", "สัญญาเช่า.pdf", "lease.pdf"], ["image", "โลโก้.svg", "logo.svg"], ["doc", "จดหมาย.docx", "letter.docx"], ["app", "โปรแกรมบัญชี.dmg", "accounting.dmg"], ["doc", "บันทึกประชุม.md", "meeting-notes.md"]]
];
const belts = () => document.querySelectorAll(".lane").forEach(lane => [...lane.children].forEach((belt, i) =>
  belt.replaceChildren(...[...FILES[i], ...FILES[i]].map(([k, th, en, bad]) =>
    make("div", { className: bad ? "file bad" : "file" }, icon(k), make("span", { textContent: L(th, en) }), make("em", {}, icon(bad ? "stop" : "check")))))));
let paused = false;
const pauseLabel = () => { $("stage").classList.toggle("paused", paused); $("pause").textContent = paused ? L("เล่นภาพต่อ", "Play animation") : L("หยุดภาพเคลื่อนไหว", "Pause animation") };
$("pause").onclick = () => { paused = !paused; pauseLabel() };

// Threat guide
let kind = 0;
const guide = focus => {
  const [name, ...parts] = KINDS[kind];
  $("kt").textContent = L(...name); ["kw", "k1", "k2", "k3"].forEach((id, i) => $(id).textContent = L(...parts[i]));
  $("panel").setAttribute("aria-labelledby", "kind" + kind);
  [...$("kinds").children].forEach((b, i) => { b.setAttribute("aria-selected", i === kind); b.tabIndex = i === kind ? 0 : -1; if (focus && i === kind) b.focus() });
};
$("kinds").onkeydown = e => { const d = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); kind = (kind + d + KINDS.length) % KINDS.length; guide(true) } };

// Exploited vulnerabilities
const VENDORS = [["ทั้งหมด", "All", () => true], ["Windows และ Microsoft", "Windows and Microsoft", v => v.vendor === "Microsoft"], ["Mac และ iPhone", "Mac and iPhone", v => v.vendor === "Apple"], ["Android และ Chrome", "Android and Chrome", v => /^(Google|Android|Qualcomm|Samsung|Arm)$/i.test(v.vendor)], ["ใช้เรียกค่าไถ่", "Used by ransomware", v => v.ransom]];
const STEP = 6;
let alerts, vendor = 0, shown = STEP;
const day = (s, opt) => new Date(s.slice(0, 10) + "T00:00:00Z").toLocaleDateString(L("th-TH", "en-GB"), { day: "numeric", month: "short", year: "numeric", timeZone: "UTC", ...opt });
const feed = () => {
  $("pick").replaceChildren(...VENDORS.map(([th, en], i) => { const b = make("button", { type: "button", textContent: L(th, en), onclick: () => { vendor = i; shown = STEP; feed(); $("pick").children[i].focus() } }); b.setAttribute("aria-pressed", i === vendor); return b }));
  $("pick").setAttribute("aria-label", L("กรองรายการ", "Filter the list"));
  $("pick").hidden = !alerts?.items;
  if (alerts === undefined) return;
  if (!alerts) { $("stamp").textContent = ""; $("feed").replaceChildren(make("p", { className: "note", textContent: L("โหลดรายการไม่ได้ในตอนนี้ ลองเปิดหน้านี้ใหม่ หรือดูที่เว็บ CISA โดยตรง", "The list could not be loaded right now. Reload the page or see it at CISA.") })); return }
  const all = alerts.items.filter(VENDORS[vendor][2]), out = [];
  if (all.length) out.push(make("ul", { className: "cves" }, ...all.slice(0, shown).map(v => {
    const p = make("p", {}, CWE[v.cwe] ? L(...CWE[v.cwe]) : v.name);
    if (v.ransom) p.append(" ", make("strong", { textContent: L("เคยถูกใช้เรียกค่าไถ่", "Used in ransomware attacks") }));
    return make("li", {}, make("time", { dateTime: v.date, textContent: day(v.date) }), make("div", {}, make("b", { textContent: v.product.startsWith(v.vendor) ? v.product : v.vendor + " " + v.product }), p),
      make("a", { href: "https://nvd.nist.gov/vuln/detail/" + encodeURIComponent(v.id), target: "_blank", rel: "noopener", textContent: v.id }));
  })));
  else out.push(make("p", { className: "note", textContent: L(`ไม่มีในกลุ่มนี้จาก ${alerts.items.length} รายการล่าสุด`, `None of these in the latest ${alerts.items.length} entries`) }));
  if (all.length > shown) out.push(make("button", { type: "button", className: "more", textContent: L("แสดงเพิ่ม", "Show more"), onclick: () => { const at = shown; shown += STEP; feed(); $("feed").querySelectorAll(".cves a")[at]?.focus({ preventScroll: true }) } }));
  $("feed").replaceChildren(...out);
  const total = alerts.total.toLocaleString("en");
  $("stamp").textContent = L(`CISA อัปเดตรายการเมื่อ ${day(alerts.updated)} มีทั้งหมด ${total} ช่องโหว่`, `CISA updated the list on ${day(alerts.updated)}. It has ${total} entries in all.`);
};

// Downloads
const button = (key, name) => {
  const p = R[key];
  return p.url ? make("a", { href: p.url, className: "btn" }, icon("down"), L("ดาวน์โหลดสำหรับ ", "Download for ") + name)
    : make("p", { className: "wait" }, icon("clock"), L("กำลังพัฒนา", "In development"));
};
const SYSTEMS = [["windows", "Windows"], ["mac", "Mac"], ["android", "Android"]];
const PACKAGES = [["deb", "Ubuntu 22.04+, Debian 12+, Mint 21+", ".deb"], ["rpm", "Fedora 36+", ".rpm"], ["tar", ["Arch และอื่น ๆ", "Arch and others"], ".tar.gz"]];
const linux = () => {
  if (!R.linux.length) return [make("p", { className: "wait" }, icon("clock"), L("กำลังพัฒนา", "In development"))];
  const rows = PACKAGES.map(([kind, name, end]) => {
    const files = R.linux.filter(f => f.kind === kind);
    if (!files.length) return "";
    if (Array.isArray(name)) name = L(...name);
    return make("li", {}, make("span", {}, make("b", { textContent: end }), " " + name), make("span", { className: "arch" }, ...files.map(f => {
      const a = make("a", { href: f.url, title: f.size, textContent: f.arch }); a.setAttribute("aria-label", `${L("ดาวน์โหลด", "Download")} ${end} ${f.arch}, ${name}`); return a;
    })));
  });
  return [make("ul", { className: "packs" }, ...rows), make("p", { className: "meta", textContent: L("x64 คือชิป Intel และ AMD ส่วน arm64 คือชิป ARM", "x64 is for Intel and AMD processors, arm64 for ARM") })];
};
const downloads = () => {
  const ready = SYSTEMS.filter(([k]) => R[k].url);
  $("herodl").replaceChildren(...(ready.length ? [...ready.map(s => button(...s)), ...(R.linux.length ? [make("a", { href: "#linux", className: "btn" }, icon("down"), L("ดาวน์โหลดสำหรับ ", "Download for ") + "Linux")] : [])] : [make("p", { className: "wait" }, icon("clock"), L("กำลังพัฒนา ยังไม่เปิดให้ดาวน์โหลด", "In development, not available to download yet"))]),
    make("a", { href: "#alerts", className: "ghost", textContent: L("ดูช่องโหว่ล่าสุด", "See the latest exploits") }));
  $("dnote").hidden = !!ready.length;
  $("get").replaceChildren(...SYSTEMS.map(([k, name]) => {
    const p = R[k], meta = [p.url && R.version && L("รุ่น ", "Version ") + R.version, p.size, p.requires].filter(Boolean).join(", ");
    return make("div", { className: "card" }, make("h3", { textContent: name }), ...(meta ? [make("p", { className: "meta", textContent: meta })] : []), button(k, name));
  }), Object.assign(make("div", { className: "card" }, make("h3", { textContent: "Linux" }), ...(R.linux.length && R.version ? [make("p", { className: "meta", textContent: L("รุ่น ", "Version ") + R.version })] : []), ...linux()), { id: "linux" }));
};

const isDark = () => root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme:dark)").matches;
const themeLabel = () => {
  const d = isDark(); $("theme").setAttribute("aria-label", L("โทนสี", "Colour theme"));
  document.querySelectorAll("#theme button").forEach(b => { const k = b.dataset.t === "dark"; b.setAttribute("aria-pressed", k === d); b.title = k ? L("โทนมืด", "Dark") : L("โทนสว่าง", "Light"); b.setAttribute("aria-label", b.title) });
};
const render = () => {
  root.lang = lang; nodes.forEach(n => n.textContent = L(TH, EN)[n.dataset.i]);
  $("lang").textContent = L("English", "ไทย"); $("lang").lang = L("en", "th");
  $("kinds").replaceChildren(...KINDS.map(([n], i) => { const b = make("button", { type: "button", id: "kind" + i, textContent: L(...n), onclick: () => { kind = i; guide() } }); b.setAttribute("role", "tab"); b.setAttribute("aria-controls", "panel"); return b }));
  themeLabel(); belts(); pauseLabel(); guide(); feed(); downloads();
};
$("lang").onclick = () => { lang = L("en", "th"); store("lang", lang); render() };
document.querySelectorAll("#theme button").forEach(b => b.onclick = () => { root.dataset.theme = b.dataset.t; store("theme", b.dataset.t); themeLabel() });
matchMedia("(prefers-color-scheme:dark)").addEventListener("change", themeLabel);
render();
fetch("/api/alerts").then(r => r.ok ? r.json() : null).catch(() => null).then(d => { alerts = d; feed() });
}
