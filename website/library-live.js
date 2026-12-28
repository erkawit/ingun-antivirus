// The parts of the knowledge base that come from /api/holes and /api/intel.
{
const B = window.BOOK, { CWE, KINDS } = window.THREATS;
let holes, intel; // undefined while loading, null when it did not work

// The same eight kinds as in the app
const TYPES = [["command", "ฉีดคำสั่ง", "Command injection", [77, 78, 88, 94, 95, 96, 917, 1336, 74]], ["sql", "SQL injection", "SQL injection", [89, 564, 943]], ["web", "เว็บและคำขอปลอม", "Web and forged requests", [79, 80, 352, 918, 611, 601, 1321, 113, 444]], ["access", "ข้ามสิทธิ์", "Access control", [287, 288, 306, 284, 285, 269, 264, 862, 863, 798, 259, 521, 290, 294, 295, 346, 639, 732, 250, 266, 1188, 552, 522, 303, 305, 922]], ["path", "เส้นทางไฟล์", "File paths", [22, 23, 24, 36, 59, 73, 98, 434, 426, 427, 428, 829, 35]], ["memory", "หน่วยความจำ", "Memory", [119, 120, 121, 122, 125, 787, 416, 415, 190, 191, 843, 476, 824, 131, 401, 404, 672, 362, 367, 704, 822, 823, 908, 20, 1284, 193, 129, 457, 835, 1285, 665]], ["data", "ข้อมูล", "Data handling", [502, 200, 201, 203, 209, 311, 312, 319, 327, 326, 330, 347, 345, 310, 693, 494, 506]]];
const TYPE = {}; TYPES.forEach(([id, , , all]) => all.forEach(n => TYPE["CWE-" + n] = id));

// tag: name, chapter, Thai, English
const TAGS = {
  phishing: ["Phishing", "", "เว็บหรือข้อความปลอมที่หลอกเอารหัสผ่าน", "Fake sites and messages that ask for passwords"],
  scam: ["Scam", "", "เว็บหลอกลวงให้โอนเงินหรือให้ข้อมูล", "Sites that trick people out of money or data"],
  cryptoscam: ["Crypto scam", "", "เว็บหลอกลงทุนหรือหลอกให้เชื่อมกระเป๋าเหรียญ", "Fake investments and sites that drain crypto wallets"],
  clickfix: ["ClickFix", "command", "หลอกให้กด Win+R แล้ววางคำสั่ง อ้างว่าเพื่อยืนยันตัวตนหรือแก้ปัญหา", "Gets you to press Win+R and paste a command, to “verify” or “fix” something"],
  fakecaptcha: ["Fake CAPTCHA", "command", "หน้ายืนยันว่าเป็นมนุษย์ปลอม ที่พาไปวางคำสั่ง", "A fake “are you human” page that leads to pasting a command"],
  rat: ["RAT", "trojan", "โทรจันที่ให้คนอื่นควบคุมเครื่องจากระยะไกล", "Trojans that let someone control the device from afar"],
  trojan: ["Trojan", "trojan", "ปลอมเป็นโปรแกรมธรรมดาเพื่อเข้าเครื่อง", "Poses as an ordinary program to get in"],
  infostealer: ["Infostealer", "stealer", "ขโมยรหัสผ่านและคุกกี้ในเบราว์เซอร์", "Steals passwords and cookies from browsers"],
  stealer: ["Stealer", "stealer", "ขโมยรหัสผ่านและคุกกี้ในเบราว์เซอร์", "Steals passwords and cookies from browsers"],
  ransomware: ["Ransomware", "ransomware", "ล็อกไฟล์แล้วเรียกเงิน", "Locks files and demands money"],
  valleyrat: ["ValleyRAT", "trojan", "โทรจันควบคุมเครื่อง มักมากับตัวติดตั้งโปรแกรมปลอม", "A remote control trojan, often inside fake installers"],
  asyncrat: ["AsyncRAT", "trojan", "โทรจันควบคุมเครื่องที่หาใช้ได้ทั่วไป มักมาทางอีเมล", "A freely available remote control trojan, often sent by email"],
  xworm: ["XWorm", "trojan", "โทรจันที่ควบคุมเครื่องและขโมยข้อมูลได้", "A trojan that controls the device and steals data"],
  remcos: ["Remcos", "trojan", "โปรแกรมควบคุมระยะไกลที่ถูกนำมาใช้โจมตี", "Remote control software misused in attacks"],
  vidar: ["Vidar", "stealer", "ขโมยรหัสผ่าน คุกกี้ และกระเป๋าเหรียญ", "Steals passwords, cookies and crypto wallets"],
  lumma: ["Lumma", "stealer", "ตัวขโมยข้อมูลที่ให้เช่าใช้ มักมากับโปรแกรมเถื่อนและ ClickFix", "A stealer for rent, often in pirated software and ClickFix pages"],
  redline: ["RedLine", "stealer", "ขโมยรหัสผ่านที่บันทึกในเบราว์เซอร์", "Steals passwords saved in browsers"],
  formbook: ["FormBook", "stealer", "ดักสิ่งที่พิมพ์และข้อมูลที่กรอกในเว็บ", "Captures typing and what you enter on websites"],
  agenttesla: ["Agent Tesla", "stealer", "ดักการพิมพ์และขโมยรหัสผ่านอีเมล", "Logs typing and steals email passwords"],
  guloader: ["GuLoader", "trojan", "ตัวเปิดทางที่ดาวน์โหลดมัลแวร์ตัวอื่นตามมา", "Gets in first and downloads other malware"],
  magecart: ["Magecart", "stealer", "ฝังโค้ดในร้านค้าออนไลน์เพื่อดักเลขบัตร", "Code planted in online shops to capture card numbers"],
  aitm: ["AiTM", "stealer", "เว็บคั่นกลางที่ขโมยการเข้าสู่ระบบได้แม้ใช้ยืนยันสองขั้นตอน", "A site in the middle that steals logins even with two-step verification"],
  c2: ["C2", "", "เซิร์ฟเวอร์ที่ใช้สั่งงานเครื่องที่ติดมัลแวร์", "Servers that command infected devices"],
  botnet: ["Botnet", "worm", "เครื่องที่ติดมัลแวร์จำนวนมากซึ่งถูกสั่งงานพร้อมกัน", "Many infected devices under one command"],
  cobaltstrike: ["Cobalt Strike", "trojan", "เครื่องมือทดสอบเจาะระบบที่ถูกนำมาใช้โจมตีองค์กร", "A penetration testing tool misused against organisations"],
  sliver: ["Sliver", "trojan", "เครื่องมือควบคุมเครื่องแบบเปิดที่ผู้โจมตีใช้แทน Cobalt Strike", "An open tool that attackers use instead of Cobalt Strike"],
  android: ["Android malware", "trojan", "แอพ Android อันตราย มักส่งมาเป็นไฟล์ APK", "Harmful Android apps, often sent as APK files"],
  spyware: ["Spyware", "spyware", "แอบดูข้อความ ตำแหน่ง หรือกล้อง", "Watches messages, location or the camera"],
  webshell: ["Web shell", "command", "ไฟล์ที่ผู้โจมตีวางไว้บนเว็บเพื่อสั่งเซิร์ฟเวอร์", "A file left on a website to command its server"],
  apt: ["APT", "", "กลุ่มโจมตีที่มีเป้าหมายเจาะจงและทำต่อเนื่อง", "Groups that pick their targets and persist"],
  kimsuky: ["Kimsuky", "trojan", "กลุ่มที่นักวิจัยเชื่อมโยงกับเกาหลีเหนือ มักส่งเอกสารหลอกทางอีเมล", "A group researchers link to North Korea, known for bait documents in email"],
  lazarus: ["Lazarus", "trojan", "กลุ่มที่นักวิจัยเชื่อมโยงกับเกาหลีเหนือ มักเล็งวงการเหรียญและนักพัฒนา", "A group researchers link to North Korea that goes after crypto and developers"]
};
const PASS = /^(malware|opendir|dprk|ioc|iocs|infosec|threatintel|cybersecurity|cti|osint)$/; // too general to say anything
const about = tag => TAGS[tag] || (/ransom|locker$/.test(tag) ? [tag, "ransomware", "แรนซัมแวร์ที่เพิ่งถูกพูดถึง ยังไม่มีคำอธิบายเฉพาะ", "Ransomware that was reported lately. No description of its own yet"]
  : /stealer$/.test(tag) ? [tag, "stealer", "ตัวขโมยข้อมูลที่เพิ่งถูกพูดถึง ยังไม่มีคำอธิบายเฉพาะ", "An infostealer that was reported lately. No description of its own yet"]
  : /(rat|loader|bot|backdoor)$/.test(tag) ? [tag, "trojan", "โทรจันที่เพิ่งถูกพูดถึง ยังไม่มีคำอธิบายเฉพาะ", "A trojan that was reported lately. No description of its own yet"] : null);
const seen = () => (intel?.findings?.tags || []).filter(t => !PASS.test(t.tag)).map(t => ({ ...t, about: about(t.tag) })).filter(t => t.about);

const day = (s, L) => new Date(s.slice(0, 10) + "T00:00:00Z").toLocaleDateString(L("th-TH", "en-GB"), { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
const moment = (t, L) => new Date(t).toLocaleString(L("th-TH", "en-GB"), { day: "numeric", month: "short", year: "numeric", hour: "2-digit", minute: "2-digit" });
// Sources give UTC without always saying so.
const utc = s => new Date(/Z|[+-]\d\d:?\d\d$/.test(s) ? s : s.replace(" ", "T") + "Z");
const product = v => v[2].startsWith(v[1]) ? v[2] : v[1] + " " + v[2];
const missing = (box, data, { el, L }) => { if (data) return false; box.append(el("p", "quiet", data === undefined ? L("กำลังโหลดข้อมูลล่าสุด", "Loading the latest data") : L("โหลดข้อมูลไม่ได้ในตอนนี้ ลองเปิดหน้านี้ใหม่อีกครั้ง หรือเปิดดูที่ต้นทางในหน้าแหล่งข้อมูล", "The data could not be loaded right now. Reload the page, or open the source from the sources page."))); return true };

const row = (v, { el, L }) => {
  const li = el("li"), r = el("div", "r"), p = el("p"), a = el("a", "", v[0]), when = el("time", "", day(v[4], L)); when.dateTime = v[4]; a.href = "https://nvd.nist.gov/vuln/detail/" + encodeURIComponent(v[0]); a.target = "_blank"; a.rel = "noopener";
  p.append(CWE[v[5]] ? L(...CWE[v[5]]) : v[3], " "); if (v[6]) p.append(el("span", "tag bad", L("ใช้เรียกค่าไถ่", "Used by ransomware")));
  r.append(el("b", "", product(v)), a, p, when); li.append(r); return li;
};

let word = "", type = "", ransom = false, shown = 20;
const match = (v, words) => { const s = (v[0] + " " + product(v) + " " + v[3]).toLowerCase(); return words.every(w => s.includes(w)) };
const facts = (box, all, { el }) => { const f = el("div", "facts"); all.forEach(([n, t]) => { const d = el("div"); d.append(el("b", "", n), el("span", "", t)); f.append(d) }); box.append(f) };

B.widgets = {
  holes(box, k) {
    const { el, button, L } = k; if (missing(box, holes, k)) return;
    const asked = decodeURIComponent(location.hash).match(/^#holes\/q=(.*)$/); if (asked) { word = asked[1]; type = ""; ransom = false; shown = 20; history.replaceState(null, "", "#holes") }
    const ask = el("div", "ask"), i = el("input"), quick = el("div", "chips"), kinds = el("div", "chips"), out = el("div"); out.setAttribute("aria-live", "polite");
    i.type = "search"; i.value = word; i.placeholder = L("เช่น Chrome, WinRAR, TP-Link หรือ CVE-2021-44228", "Such as Chrome, WinRAR, TP-Link or CVE-2021-44228"); i.setAttribute("aria-label", L("ชื่อโปรแกรม ยี่ห้อ หรือ CVE", "Product, brand or CVE")); ask.append(i);
    const draw = () => {
      const words = word.toLowerCase().split(/\s+/).filter(Boolean), hit = holes.items.filter(v => match(v, words) && (!type || (TYPE[v[5]] || "other") === type) && (!ransom || v[6]));
      kinds.replaceChildren(...[["", "ทุกแบบ", "All kinds"], ...TYPES, ["other", "อื่น ๆ", "Other"]].map(([id, th, en]) => { const b = button("btn", L(th, en), () => { type = id; shown = 20; draw() }); b.setAttribute("aria-pressed", type === id); return b }), (() => { const b = button("btn", L("ใช้เรียกค่าไถ่", "Used by ransomware"), () => { ransom = !ransom; shown = 20; draw() }); b.setAttribute("aria-pressed", ransom); return b })());
      const list = el("ul", "rows"); list.append(...hit.slice(0, shown).map(v => row(v, k)));
      out.replaceChildren(el("p", "stamp", hit.length ? L(`พบ ${hit.length.toLocaleString()} จาก ${holes.items.length.toLocaleString()} รายการ`, `${hit.length.toLocaleString()} of ${holes.items.length.toLocaleString()} entries`) : L("ไม่พบในรายการนี้ ซึ่งแปลว่ายังไม่มีรายงานใน CISA KEV ไม่ได้แปลว่าไม่มีช่องโหว่ จึงควรอัปเดตอยู่เสมอ", "Not in this list. That means no entry in CISA KEV, not that it has no holes, so keep it updated.")), list);
      if (hit.length > shown) out.append(button("btn", L("แสดงเพิ่ม", "Show more"), () => { const at = shown; shown += 20; draw(); out.querySelectorAll(".rows a")[at]?.focus({ preventScroll: true }) }));
    };
    i.oninput = () => { word = i.value; shown = 20; draw() };
    ["Microsoft", "Apple", "Android", "Chrome", "WinRAR", "WordPress", "Cisco"].filter(t => holes.items.some(v => match(v, [t.toLowerCase()]))).forEach(t => quick.append(button("btn", t, () => { i.value = word = t; shown = 20; draw() })));
    box.append(ask, quick, el("p", "stamp", L("ผู้โจมตีทำอะไรได้", "What it lets attackers do")), kinds, out, el("p", "src", L("ข้อมูลจาก CISA KEV ชุดวันที่ ", "Data from CISA KEV, released ") + moment(holes.updated, L))); draw();
  },
  seen(box, k) {
    const { el, L } = k, f = intel && intel.findings; if (missing(box, intel === undefined ? undefined : f, k)) return;
    const all = seen(), most = Math.max(...all.map(t => t.reports)), list = el("ul", "rows");
    list.append(...all.map(t => {
      const li = el("li"), r = el("div", "r"), bar = el("div", "meter"), fill = el("i"), p = el("p", "", L(t.about[2], t.about[3]) + " "); fill.style.width = Math.max(1, t.reports / most * 100) + "%"; bar.append(fill);
      if (t.about[1]) { const a = el("a", "", L("วิธีรับมือ", "What to do")); a.href = "#" + t.about[1]; p.append(a) }
      r.append(el("b", "", t.about[0]), el("span", "", L(`${t.reports.toLocaleString()} รายงาน`, `${t.reports.toLocaleString()} reports`)), p, el("time", "", L("ล่าสุด ", "Last ") + day(t.last, L))); li.append(r, bar); return li;
    }));
    box.append(el("p", "stamp", L(`นับจากรายงานระหว่าง ${day(f.since, L)} ถึง ${day(f.updated, L)}`, `Counted from reports between ${day(f.since, L)} and ${day(f.updated, L)}`)), list, el("p", "src", L("ข้อมูลจาก TweetFeed รายงานล่าสุดเมื่อ ", "Data from TweetFeed, latest report ") + moment(utc(f.updated), L)));
  },
  fresh(box, k) {
    const { L } = k; if (missing(box, holes === null && intel ? intel : holes, k)) return;
    const all = [], f = intel && intel.findings, d = intel && intel.definitions;
    if (holes) { const month = new Date(Date.now() - 30 * 864e5).toISOString().slice(0, 10); all.push([holes.items.length.toLocaleString(), L("ช่องโหว่ที่ถูกโจมตีจริง", "holes used in real attacks")], [holes.items.filter(v => v[4] >= month).length, L("ช่องโหว่ที่เพิ่มใน 30 วัน", "holes added in 30 days")], [day(holes.updated, L), L("CISA ปรับรายการล่าสุด", "last change by CISA")]) }
    if (f) all.push([day(f.updated, L), L("รายงานมัลแวร์ล่าสุด", "latest malware report")]);
    if (d) all.push([day(new Date(d.time * 1000).toISOString(), L), L("ฐานข้อมูลของแอพรุ่นล่าสุด", "latest definitions of the app")]);
    facts(box, all, k);
  },
  newest(box, k) { const { el, L } = k; if (missing(box, holes, k)) return; const ul = el("ul", "rows"); ul.append(...holes.items.slice(0, 5).map(v => row(v, k))); const a = el("a", "btn", L("ดูทั้งหมด", "See them all")); a.href = "#holes"; box.append(ul, a) },
  related(box, k) {
    const { el, L } = k, all = seen().filter(t => t.about[1] === box.dataset.kind).slice(0, 6), hit = box.dataset.kind === "ransomware" && holes ? holes.items.filter(v => v[6]).slice(0, 5) : box.dataset.kind === "command" && holes ? holes.items.filter(v => TYPE[v[5]] === "command").slice(0, 5) : [];
    if (all.length) { const ul = el("ul"); all.forEach(t => ul.append(el("li", "", `${t.about[0]}: ${L(`${t.reports} รายงานในเดือนที่ผ่านมา`, `${t.reports} reports in the past month`)}`))); box.append(el("h3", "", L("ที่เพิ่งพบในกลุ่มนี้", "Seen lately")), ul) }
    if (hit.length) { const ul = el("ul", "rows"); ul.append(...hit.map(v => row(v, k))); box.append(el("h3", "", L("ช่องโหว่ล่าสุดที่เกี่ยวข้อง", "Latest related holes")), ul) }
  },
  definitions(box, k) {
    const { el, L } = k, d = intel && intel.definitions;
    if (!d) return void box.append(el("p", "", intel ? L("ฐานข้อมูลของแอพจะเผยแพร่พร้อมแอพรุ่นแรก เมื่อถึงตอนนั้น เลขรุ่นและจำนวนจะขึ้นตรงนี้เอง", "The app’s definitions will be published together with its first version. Their version and size will then appear here by themselves.") : L("ตรวจสถานะไม่ได้ในตอนนี้", "The status could not be loaded right now.")));
    const c = d.counts, n = x => (x || 0).toLocaleString(), all = (c.md5 || 0) + (c.sha1 || 0) + (c.sha256 || 0);
    facts(box, [[n(c.sure), L("ลายนิ้วมือไฟล์อันตรายที่ยืนยันแล้ว", "confirmed hashes of malicious files")], [n(all - (c.sure || 0)), L("ลายนิ้วมือที่ยังไม่ยืนยัน", "unconfirmed hashes")], [n(c.sites), L("เว็บอันตราย", "dangerous sites")], [n(c.holes), L("ช่องโหว่", "holes")], [n(c.rules), L("กฎตรวจ", "scan rules")]], k);
    box.append(el("p", "stamp", L("รุ่น ", "Version ") + d.version + ", " + moment(d.time * 1000, L)));
  },
  news(box, k) {
    const { el, L } = k, list = el("ul", "rows"), th = L(true, false), all = [...(intel?.news || [])].sort((a, b) => ((b.lang === "th") === th) - ((a.lang === "th") === th) || b.time - a.time);
    list.append(...all.slice(0, 40).map(n => { const li = el("li"), r = el("div", "r"), a = el("a", "", n.title), b = el("b"); a.href = n.url; a.target = "_blank"; a.rel = "noopener"; a.lang = n.lang; b.append(a); r.append(b, el("time", "", day(new Date(n.time * 1000).toISOString(), L)), el("p", "", n.source)); li.append(r); return li }));
    box.append(list);
  }
};

// The search on the left finds holes and tags as well.
B.more = (words, { L }) => [
  ...seen().filter(t => words.every(w => (t.tag + " " + t.about.join(" ")).toLowerCase().includes(w))).slice(0, 3).map(t => ["#seen", t.about[0], L(`${t.reports} รายงานในเดือนที่ผ่านมา`, `${t.reports} reports in the past month`)]),
  ...(holes ? (n => n ? [["#holes/q=" + encodeURIComponent(words.join(" ")), L(`ช่องโหว่ ${n.toLocaleString()} รายการ`, `${n.toLocaleString()} exploited holes`), L("เปิดผลการค้นหานี้", "Open these results")]] : [])(holes.items.filter(v => match(v, words)).length) : [])
];

B.ready = kit => {
  const get = url => fetch(url).then(r => r.ok ? r.json() : null).catch(() => null);
  get("/api/holes").then(d => { holes = d; kit.redraw() });
  get("/api/intel").then(d => {
    intel = d;
    if (d?.news?.length) B.PAGES.splice(3, 0, { id: "news", g: "live", mood: "happy", th: { t: "ข่าวความปลอดภัย", s: "หัวข้อข่าวชุดเดียวกับที่แสดงในแอพ กดเพื่ออ่านที่เว็บต้นทาง", b: `<div data-w="news"></div>` }, en: { t: "Security news", s: "The same headlines as in the app. Each opens at its source.", b: `<div data-w="news"></div>` } });
    kit.redraw("holes"); // nothing on that page changes, and somebody may be typing there
  });
};
}
