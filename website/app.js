{
const $ = id => document.getElementById(id), root = document.documentElement, R = window.RELEASE;
const EN = {
  skip: "Skip to content", n1: "What we are building", n2: "Know the threats", n3: "Latest exploits", n4: "Download",
  h1: "Guards your device without weighing it down",
  sub: "IngUn Antivirus is protection against viruses and malware that we are making light and easy to use, for Windows, Mac and Android.",
  cap: "Concept illustration, not the app itself",
  p0: "What we are building for the first version", p0b: "These are our goals for the first version, not a list of what works today. When a part is finished and tested, this page will say so, with real measurements.",
  p1: "Light enough to leave on all day", p1b: "As little memory and battery as possible, so older and modest devices stay comfortable to use.",
  p2: "Quick checks, plain answers", p2b: "It should tell you what was found, how serious it is and which button to press next, with no technical terms to learn.",
  p3: "Works together with IngUn Browser", p3b: "An add-on for our own browser, to warn you while you are still on the web page or downloading the file.",
  p4: "Updates without leaving the app", p4b: "When a fix is ready, the app will notify you and update right there. No trip back to this website.",
  p5: "Keeps up with new threats", p5b: "We will keep teaching the app about new viruses, security holes and dangerous commands. The news on security holes is already on this page.",
  t0: "Know the threat before it knows you", t0b: "Choose a kind to see how it gets in, what to look for and what you can do today.",
  k1: "How it gets in", k2: "What to look for", k3: "Do this today",
  a0: "Security holes being used in real attacks", a0b: "This list comes from CISA, the US cybersecurity agency, and refreshes by itself. If you see something you use, update it now.", a1: "Loading the latest entries", a2: "See the full list at CISA",
  d0: "Download IngUn Antivirus", d0b: "This page will be the only place for the installer. If you find a file called IngUn Antivirus anywhere else right now, do not open it: we have not released any version yet.",
  f0: "While you wait, try the other IngUn apps", f1: "Two folders side by side on one screen", f2: "Browse without the weight. First version in development", f3: "Compress and lock files", f4: "Plays music and video. First version in development",
  db: "Buy the team a coffee", top: "Back to top"
};
// [Thai, English] throughout: name, what it is, how it gets in, what to look for, what to do
const KINDS = [
  [["แรนซัมแวร์", "Ransomware"], ["เข้ารหัสไฟล์ของคุณจนเปิดไม่ได้ แล้วเรียกเงินแลกกับการปลดล็อก", "Encrypts your files so they will not open, then demands money to unlock them."], ["ไฟล์แนบในอีเมล โปรแกรมเถื่อน และเครื่องที่เปิดให้ควบคุมระยะไกลด้วยรหัสผ่านเดาง่าย", "Email attachments, pirated software, and computers open to remote control with a weak password."], ["นามสกุลไฟล์เปลี่ยนไปพร้อมกันหลายไฟล์ และมีข้อความเรียกค่าไถ่บนหน้าจอ", "Many files change extension at once and a ransom note appears."], ["สำรองไฟล์สำคัญไว้ในไดรฟ์ที่ถอดเก็บได้ ถ้าโดนแล้วให้ตัดเน็ตทันที และอย่ารีบจ่ายเงิน เพราะจ่ายแล้วอาจไม่ได้ไฟล์คืน", "Back up important files to a drive you can unplug. If you are hit, disconnect from the network at once, and do not rush to pay: paying may not bring your files back."]],
  [["ตัวขโมยข้อมูล", "Infostealers"], ["แอบเก็บรหัสผ่าน คุกกี้ และข้อมูลบัตรในเบราว์เซอร์ แล้วส่งออกไป", "Quietly collects passwords, cookies and card details from your browser and sends them away."], ["ตัวแคร็กเกมหรือโปรแกรม โฆษณาปลอมบนหน้าค้นหา และส่วนเสริมเบราว์เซอร์ปลอม", "Cracks for games and software, fake ads in search results, and fake browser extensions."], ["มักไม่มีอาการบนเครื่อง สัญญาณแรกคือมีการแจ้งเตือนเข้าสู่ระบบที่คุณไม่ได้ทำ", "Usually nothing on the device. The first sign is a login alert you did not cause."], ["เปิดการยืนยันสองขั้นตอนให้อีเมลและบัญชีธนาคาร ถ้าสงสัยว่าโดน ให้เปลี่ยนรหัสผ่านจากเครื่องอื่น แล้วออกจากระบบทุกอุปกรณ์", "Turn on two-step verification for email and banking. If you suspect one, change passwords from another device and sign out everywhere."]],
  [["โทรจัน", "Trojans"], ["ปลอมเป็นโปรแกรมหรือเอกสารธรรมดา แล้วเปิดทางให้คนอื่นเข้ามาในเครื่อง", "Poses as an ordinary program or document, then lets someone else in."], ["ไฟล์ติดตั้งจากเว็บที่ไม่ใช่ผู้ผลิต ไฟล์ APK ที่ส่งมาในแชต และไฟล์ที่ซ่อนนามสกุล เช่น ใบแจ้งหนี้.pdf.exe", "Installers from sites other than the maker’s, APK files sent in chats, and files that hide their type, such as invoice.pdf.exe."], ["มีโปรแกรมที่ไม่ได้ลงเอง หรือแอพขอสิทธิ์ช่วยเหลือการเข้าถึงโดยไม่มีเหตุผล", "Programs you did not install, or an app asking for accessibility access for no clear reason."], ["ดาวน์โหลดจากเว็บผู้ผลิตหรือสโตร์ทางการเท่านั้น และตั้งค่าให้ Windows แสดงนามสกุลไฟล์", "Download only from the maker or an official store, and set Windows to show file extensions."]],
  [["ไวรัส", "Viruses"], ["ฝังตัวในไฟล์อื่น แล้วแพร่ต่อทุกครั้งที่ไฟล์นั้นถูกเปิด", "Attaches itself to other files and spreads each time one is opened."], ["แฟลชไดรฟ์ โปรแกรมที่ส่งต่อกัน และมาโครในไฟล์เอกสาร", "USB drives, programs passed between people, and macros in documents."], ["โปรแกรมที่เคยใช้ได้เปิดไม่ขึ้น หรือขนาดไฟล์โปรแกรมเปลี่ยนเอง", "Programs that used to work stop opening, or program files change size by themselves."], ["อย่ากดเปิดใช้มาโครในเอกสารที่ไม่รู้ที่มา และสแกนแฟลชไดรฟ์ก่อนเปิดไฟล์", "Do not enable macros in documents from unknown sources, and scan USB drives before opening files."]],
  [["เวิร์ม", "Worms"], ["แพร่จากเครื่องหนึ่งไปอีกเครื่องผ่านเครือข่ายได้เอง โดยไม่ต้องมีใครกดอะไร", "Spreads from one device to the next over the network, with nobody clicking anything."], ["ช่องโหว่ของระบบที่ยังไม่ได้อัปเดต และรหัสผ่านเริ่มต้นของเราเตอร์หรือกล้อง", "Security holes in systems that have not been updated, and default passwords on routers and cameras."], ["เน็ตช้าผิดปกติทั้งบ้านหรือทั้งสำนักงาน และมีหลายเครื่องมีอาการพร้อมกัน", "The whole home or office network slows down, and several devices act up together."], ["เปิดอัปเดตอัตโนมัติทุกเครื่อง และเปลี่ยนรหัสผ่านเริ่มต้นของอุปกรณ์ในบ้าน", "Turn on automatic updates everywhere and change the default passwords on devices at home."]],
  [["สปายแวร์", "Spyware"], ["แอบดูข้อความ ตำแหน่ง กล้อง หรือสิ่งที่คุณพิมพ์", "Watches your messages, location, camera or what you type."], ["แอพที่ดูไม่มีพิษภัย ลิงก์ในข้อความ หรือคนใกล้ตัวที่หยิบเครื่องไปติดตั้ง", "Harmless-looking apps, links in messages, or someone close to you installing it on your device."], ["แบตหมดเร็วหรือเครื่องร้อนตอนไม่ได้ใช้ และไฟกล้องหรือไมค์ติดเอง", "Battery drains or the device warms up while idle, and the camera or microphone light comes on by itself."], ["ตรวจว่าแอพไหนมีสิทธิ์ใช้กล้อง ไมค์ และตำแหน่ง ลบแอพที่ไม่รู้จัก และตั้งรหัสล็อกหน้าจอที่ไม่มีใครรู้", "Check which apps can use the camera, microphone and location, remove any you do not know, and use a screen lock code nobody else knows."]],
  [["รูตคิต", "Rootkits"], ["ซ่อนตัวลึกในระบบ เพื่อพรางมัลแวร์ตัวอื่นไม่ให้ถูกพบ", "Hides deep in the system to keep other malware from being found."], ["โปรแกรมที่ขอสิทธิ์ผู้ดูแลระบบ และไดรเวอร์หรือตัวแคร็กที่มีช่องโหว่", "Programs that ask for administrator rights, and vulnerable drivers or cracks."], ["โปรแกรมป้องกันไวรัสถูกปิดเองหรือเปิดไม่ได้ และการตั้งค่าระบบเปลี่ยนกลับเอง", "Antivirus software switches off or will not start, and system settings change back by themselves."], ["เปิด Secure Boot ไว้ และกดอนุญาตสิทธิ์ผู้ดูแลเฉพาะโปรแกรมที่คุณตั้งใจติดตั้ง ถ้าโดนแล้ว ทางที่ชัวร์กว่าคือลงระบบใหม่", "Keep Secure Boot on and grant administrator rights only to programs you meant to install. If you are hit, reinstalling the system is the safer way out."]],
  [["ช่องโหว่ระบบ", "Security holes"], ["ข้อผิดพลาดในโปรแกรมที่ผู้โจมตีใช้เข้าเครื่องได้ แม้คุณไม่ได้ทำอะไรผิด", "Mistakes in software that let attackers in, even when you did nothing wrong."], ["ระบบ เบราว์เซอร์ เราเตอร์ หรือโปรแกรมเซิร์ฟเวอร์ที่ยังไม่ได้ติดตั้งตัวแก้ไข", "Systems, browsers, routers or server software without the latest fixes."], ["ส่วนใหญ่ไม่มีสัญญาณให้เห็น จึงต้องตามข่าวและอัปเดตให้ทัน", "There is usually nothing to see, which is why news and updates matter."], ["อัปเดตระบบและเบราว์เซอร์วันนี้ และเลิกใช้รุ่นที่ผู้ผลิตหยุดดูแลแล้ว ดูรายการที่กำลังถูกโจมตีได้ด้านล่าง", "Update your system and browser today, and stop using versions the maker no longer supports. See the ones under attack below."]],
  [["คำสั่งอันตราย", "Dangerous commands"], ["หลอกให้คุณหรือเซิร์ฟเวอร์รันคำสั่งของผู้โจมตีเอง", "Tricks you or a server into running the attacker’s own commands."], ["หน้าเว็บปลอมที่บอกให้กด Win+R แล้ววางข้อความเพื่อยืนยันว่าเป็นมนุษย์ ส่วนเว็บไซต์มักโดนผ่านช่องกรอกข้อมูลที่ไม่ได้ตรวจ", "Fake pages that ask you to press Win+R and paste something to prove you are human. Websites are hit through form fields that are not checked."], ["มีเว็บหรือคนในสายขอให้เปิด Terminal, PowerShell หรือ Run แล้ววางข้อความ", "A website or caller asks you to open Terminal, PowerShell or Run and paste text."], ["อย่าวางคำสั่งที่คุณไม่เข้าใจ ไม่มีเว็บจริงไหนตรวจว่าเป็นมนุษย์ด้วยวิธีนี้ ถ้าคุณทำเว็บ ให้ใช้ parameterized query และตรวจข้อมูลทุกช่อง", "Never paste a command you do not understand. No genuine site checks for humans this way. If you build websites, use parameterized queries and validate every field."]]
];
// What the weakness lets an attacker do, by CWE number
const CWE = {};
[[[78, 77, 94, 95, 1336, 917], "ทำให้ผู้โจมตีรันคำสั่งของตัวเองได้", "Lets attackers run their own commands"],
 [[89, 91, 943], "แทรกคำสั่งเข้าไปในฐานข้อมูลได้", "Lets attackers slip commands into the database"],
 [[287, 288, 306, 290, 1390, 294, 304, 305], "ข้ามการยืนยันตัวตนได้", "Lets attackers skip the login check"],
 [[284, 285, 862, 863, 639, 269, 648, 250, 266, 732], "ได้สิทธิ์เกินกว่าที่ควร", "Gives attackers more rights than they should have"],
 [[22, 23, 24, 35, 36, 73, 59], "เข้าถึงไฟล์นอกเขตที่อนุญาตได้", "Lets attackers reach files that should be off limits"],
 [[787, 416, 119, 120, 121, 122, 125, 415, 843, 190, 476, 824, 457, 131, 191], "จัดการหน่วยความจำผิดพลาด", "Mishandles memory"],
 [[918], "หลอกให้เซิร์ฟเวอร์ส่งคำขอแทนผู้โจมตี", "Makes the server send requests for the attacker"],
 [[502], "เปิดข้อมูลที่ผู้โจมตีส่งมาโดยไม่ตรวจ", "Opens data from attackers without checking it"],
 [[434], "อัปโหลดไฟล์อันตรายขึ้นไปได้", "Lets attackers upload dangerous files"],
 [[79, 80], "ฝังสคริปต์ในหน้าเว็บได้", "Lets attackers plant scripts in web pages"],
 [[798, 259, 321, 1392], "มีรหัสผ่านหรือกุญแจฝังมาในโปรแกรม", "Has a password or key built in"],
 [[347, 345, 295], "ไม่ตรวจว่าข้อมูลเป็นของจริง", "Does not check that data is genuine"],
 [[200, 203, 532, 522, 312, 319], "ทำให้ข้อมูลรั่วไหล", "Leaks information"],
 [[470, 829, 494, 1321], "ทำให้โปรแกรมเรียกใช้โค้ดที่ไม่ควรเรียก", "Makes the program run code it should not"],
 [[506], "มีโค้ดอันตรายแฝงมา", "Ships with malicious code inside"],
 [[693, 358, 636], "ข้ามระบบป้องกันได้", "Lets attackers get around protection"]
].forEach(([ids, ...t]) => ids.forEach(n => CWE["CWE-" + n] = t));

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
const downloads = () => {
  const ready = SYSTEMS.filter(([k]) => R[k].url);
  $("herodl").replaceChildren(...(ready.length ? ready.map(s => button(...s)) : [make("p", { className: "wait" }, icon("clock"), L("กำลังพัฒนา ยังไม่เปิดให้ดาวน์โหลด", "In development, not available to download yet"))]),
    make("a", { href: "#alerts", className: "ghost", textContent: L("ดูช่องโหว่ล่าสุด", "See the latest exploits") }));
  $("dnote").hidden = !!ready.length;
  $("get").replaceChildren(...SYSTEMS.map(([k, name]) => {
    const p = R[k], meta = [p.url && R.version && L("รุ่น ", "Version ") + R.version, p.size, p.requires].filter(Boolean).join(", ");
    return make("div", { className: "card" }, make("h3", { textContent: name }), ...(meta ? [make("p", { className: "meta", textContent: meta })] : []), button(k, name));
  }));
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
