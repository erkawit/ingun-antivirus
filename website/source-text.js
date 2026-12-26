// How to check what the app does. Every statement was read from the code at `commit`; when the app changes, read it again and move the commit.
{
const NET = [
  ["definitions.signed, malware.bin, sites.bin, catalog.json, holes.json, news.json", "ฐานข้อมูลภัย รายการช่องโหว่ และหัวข้อข่าว", "Definitions, list of holes and headlines", "ทุก 6 ชั่วโมง หรือเมื่อกดอัปเดต", "Every 6 hours, or when you ask"],
  ["update.signed", "ดูว่ามีแอพรุ่นใหม่ไหม", "Is there a new version?", "ทุก 6 ชั่วโมง เมื่อเปิดแอพแต่ไม่เกินชั่วโมงละครั้ง หรือเมื่อกดตรวจ", "Every 6 hours, when you open the app but at most once an hour, or when you ask"],
  ["ตัวติดตั้งรุ่นใหม่|The new installer", "อัปเดตแอพ", "Updates the app", "เมื่อคุณกดดาวน์โหลดเท่านั้น", "Only when you press download"]
];
const net = n => `<div class="wide"><table><tr><th>${n ? "File" : "ไฟล์"}</th><th class="l">${n ? "What for" : "ใช้ทำอะไร"}</th><th class="l">${n ? "When" : "เมื่อไร"}</th></tr>${NET.map(r => `<tr><td>${r[0].includes("|") ? r[0].split("|")[n] : r[0].split(", ").map(x => `<code>${x}</code>`).join(" ")}</td><td class="l">${r[1 + n]}</td><td class="l">${r[3 + n]}</td></tr>`).join("")}</table></div>`;
const MAP = [
  ["windows mac", "desktop/src/fetch.rs", "คำสั่งดาวน์โหลดทั้งหมดของแอพ มีไฟล์เดียว 41 บรรทัด", "Every download the app makes. One file, 41 lines"],
  ["windows mac", "desktop/src/update.rs", "ตรวจและติดตั้งรุ่นใหม่", "Looks for new versions and installs them"],
  ["windows mac", "desktop/src/signed.rs", "ตรวจลายเซ็นของรุ่นใหม่และฐานข้อมูล", "Checks the signature of new versions and definitions"],
  ["windows mac", "desktop/src/setup.rs", "หน้าจอของตัวติดตั้ง", "The screens of the installer"],
  ["windows mac", "desktop/src/defs.rs", "อ่านและตรวจฐานข้อมูลภัย", "Reads and verifies the definitions"],
  ["windows mac", "desktop/src/scan.rs", "ตัดสินว่าไฟล์อันตรายหรือไม่", "Decides whether a file is dangerous"],
  ["windows mac", "desktop/src/guard.rs", "เฝ้าไฟล์ใหม่ และไอคอนเล็ก", "Watches new files, and the small icon"],
  ["windows mac", "desktop/src/quarantine.rs", "กักกัน นำกลับ และลบ", "Quarantine, restore and delete"],
  ["windows mac", "desktop/src/platform.rs", "ส่วนที่คุยกับ Windows และ macOS เช่น เปิดพร้อมเครื่อง", "Talks to Windows and macOS, for example to start with the system"],
  ["windows mac", "desktop/Cargo.toml", "รายชื่อไลบรารีที่ใช้", "The libraries it uses"],
  ["android", "android/app/src/main/AndroidManifest.xml", "สิทธิ์ทั้งหมดที่แอพขอ", "Every permission it asks for"],
  ["android", "android/app/src/main/java/com/ingun/antivirus/Defs.java", "ดาวน์โหลดและตรวจฐานข้อมูล", "Downloads and verifies the definitions"],
  ["android", "android/app/src/main/java/com/ingun/antivirus/Signed.java", "ตรวจลายเซ็นของรุ่นใหม่และฐานข้อมูล", "Checks the signature of new versions and definitions"],
  ["android", "android/app/src/main/java/com/ingun/antivirus/Updates.java", "ตรวจและติดตั้งรุ่นใหม่", "Looks for new versions and installs them"],
  ["android", "android/app/src/main/java/com/ingun/antivirus/Scanner.java", "ตัดสินว่าแอพหรือไฟล์อันตรายหรือไม่", "Decides whether an app or file is dangerous"],
  ["android", "android/app/src/main/java/com/ingun/antivirus/Guard.java", "คำตอบที่ให้ IngUn Browser", "What it answers to IngUn Browser"],
  ["windows mac android", "intel/build.py", "รวบรวมฐานข้อมูลภัยจากแหล่งเปิด", "Gathers the definitions from open sources"],
  ["windows mac android", "intel/rules.txt", "กฎตรวจพฤติกรรม อ่านได้เป็นข้อความ", "The scan rules, readable as text"],
  ["windows mac android", "SECURITY.md", "แอพป้องกันตัวเองอย่างไร และอะไรที่ยังกันไม่ได้", "How the app protects itself, and what it cannot prevent"],
  ["windows mac android", ".github/workflows/build.yml", "ขั้นตอนสร้างตัวติดตั้งบน GitHub", "How GitHub builds the installers"]
];
const map = n => `<div class="wide"><table><tr><th>${n ? "File" : "ไฟล์"}</th><th class="l">${n ? "What it does" : "ทำอะไร"}</th></tr>${MAP.map(r => `<tr data-p="${r[0]}"><td class="l"><a href="gh:${r[1]}">${r[1].split("/").pop()}</a></td><td class="l">${r[2 + n]}</td></tr>`).join("")}</table></div>`;
const PERMS = [
  ["INTERNET, ACCESS_NETWORK_STATE", "ดาวน์โหลดฐานข้อมูลและรุ่นใหม่ และดูว่ามีเน็ตไหม", "Download definitions and new versions, and see whether there is a connection"],
  ["QUERY_ALL_PACKAGES", "เห็นรายชื่อแอพในเครื่อง ซึ่งจำเป็นต่อการตรวจแอพ รายชื่อนี้ไม่ถูกส่งออก", "See which apps are installed, which checking them requires. The list is not sent out"],
  ["POST_NOTIFICATIONS", "เตือนเมื่อเจอภัยหรือมีรุ่นใหม่", "Warn you about threats and new versions"],
  ["RECEIVE_BOOT_COMPLETED", "ให้รอบตรวจทำงานต่อหลังเปิดเครื่องใหม่", "Keep the regular checks going after a restart"],
  ["REQUEST_DELETE_PACKAGES", "เปิดหน้าถอนแอพของ Android ซึ่งจะถามคุณก่อน", "Open Android’s uninstall page, which asks you first"],
  ["REQUEST_INSTALL_PACKAGES", "ติดตั้งแอพรุ่นใหม่เมื่อคุณกดอัปเดต", "Install a new version of itself when you press update"]
];
const perms = n => `<ul class="rows">${PERMS.map(r => `<li><b>${r[0].replace(/_/g, "_<wbr>")}</b><p>${r[1 + n]}</p></li>`).join("")}</ul>`;
const G = "https://github.com/erkawit/ingun-antivirus";

window.BOOK = {
  id: "source", title: ["ตรวจสอบซอร์สโค้ด IngUn Antivirus", "Check the source of IngUn Antivirus"], search: ["ค้นหาในหน้านี้", "Search these pages"],
  start: ["verify", "ดูวิธีตรวจด้วยตัวเอง", "How to check it yourself"], devices: true, commit: "a45ba8cb840be1d98dabc72964d9d20866103702",
  JOBS: {
    network: `<circle cx="626" cy="610" r="170"/><path d="M456 610H796M626 440Q510 610 626 780 742 610 626 440"/>`,
    stored: `<path d="M430 480H580L620 530H822V780H430Z"/>`,
    permissions: `<circle cx="530" cy="600" r="80"/><path d="M610 600H810M740 600V680M810 600V660"/>`,
    code: `<path d="M530 500 420 610 530 720M722 500 832 610 722 720M660 460 592 760"/>`,
    verify: `<circle cx="590" cy="570" r="120"/><path d="M540 572 578 608 642 540M680 660 780 760"/>`,
    limits: `<path d="M626 440 800 750H452ZM626 550V640M626 700V702"/>`
  },
  GROUPS: [{ id: "what", th: "แอพทำอะไรบ้าง", en: "What the app does" }, { id: "check", th: "ตรวจด้วยตัวเอง", en: "Check for yourself" }],
  PAGES: [
    { id: "home", g: "what", mood: "happy",
      th: { t: "หน้าแรก", h: "ไม่ต้องเชื่อเรา เปิดโค้ดดูได้", s: "โปรแกรมป้องกันไวรัสเห็นไฟล์แทบทุกไฟล์ในเครื่อง คุณจึงควรรู้ว่ามันทำอะไร เราเปิดซอร์สโค้ดทั้งหมดไว้ให้ตรวจ", b: `
<h2>สรุปสั้น ๆ</h2>
<ul><li>การสแกนทำในเครื่องของคุณ ในโค้ดไม่มีส่วนที่อัปโหลดไฟล์ รายชื่อไฟล์ ลิงก์ หรือประวัติ</li><li>แอพติดต่อที่เดียวด้วยตัวเอง คือหน้า Releases ของโครงการบน GitHub เพื่อดาวน์โหลด</li><li>ไม่มีบัญชีผู้ใช้ ไม่มีโฆษณา และไม่มีตัวเก็บสถิติการใช้งาน</li><li>แอพไม่ติดตั้งรุ่นใหม่เองโดยที่คุณไม่ได้กด และรับเฉพาะรุ่นที่มีลายเซ็นของโครงการ</li></ul>
<h2>เจาะดูทีละเรื่อง</h2><div data-cards="network stored permissions code verify limits"></div>
<h2>ข้อความนี้อ้างอิงโค้ดชุดไหน</h2><p>ทุกข้อในหน้านี้อ่านจากโค้ดรุ่น 0.1.0 ที่ <a href="gh:">commit a45ba8c</a> ซึ่งยังอยู่ระหว่างทดสอบ ลิงก์ไปที่ไฟล์จะเปิดโค้ดชุดเดียวกันนี้เสมอ เราจะตรวจซ้ำและเปลี่ยนเลขนี้เมื่อปล่อยรุ่นใหม่</p>` },
      en: { t: "Welcome", h: "Don’t take our word for it. Read the code", s: "An antivirus sees almost every file on your device, so you should know what it does. All of its source is open for you to check.", b: `
<h2>In short</h2>
<ul><li>Scanning happens on your device. The code has no part that uploads files, file names, links or history.</li><li>On its own, the app contacts one place: this project’s Releases page on GitHub, to download.</li><li>There are no accounts, no ads and no usage statistics.</li><li>It never installs a new version without you pressing the button, and accepts only versions with the project’s signature.</li></ul>
<h2>Look closer</h2><div data-cards="network stored permissions code verify limits"></div>
<h2>Which code is this about?</h2><p>Everything here was read from version 0.1.0 at <a href="gh:">commit a45ba8c</a>, which is still being tested. Links to files always open that same code. We will check again and move this number with each release.</p>` } },
    { id: "network", g: "what", mood: "look",
      th: { t: "แอพเชื่อมต่อที่ไหนบ้าง", s: "ที่เดียวที่แอพติดต่อเองคือ GitHub และเป็นการดาวน์โหลดทั้งหมด", b: `
<h2>สิ่งที่แอพดาวน์โหลด</h2><p>ทุกไฟล์มาจาก <a href="${G}/releases">github.com/erkawit/ingun-antivirus/releases</a> ผ่าน HTTPS โดย GitHub จะส่งต่อไปยังเครื่องเก็บไฟล์ของ GitHub เอง</p>${net(0)}
<p data-p="windows mac">ถ้าไม่อยากให้แอพถามหารุ่นใหม่เอง ปิด <b>ตรวจหารุ่นใหม่อัตโนมัติ</b> ในหน้าตั้งค่าได้</p>
<h2>GitHub เห็นอะไร</h2><p>เห็นหมายเลข IP ของคุณและชื่อโปรแกรม <code>IngUn-Antivirus</code> เหมือนเวลาคุณดาวน์โหลดไฟล์จากเว็บทั่วไป ไม่มีข้อมูลเกี่ยวกับไฟล์ในเครื่อง ผลสแกน หรือลิงก์ที่คุณตรวจ</p>
<h2>เมื่อคุณกดลิงก์</h2><p>ข่าว หน้าอัปเดตของผู้ผลิต และรายละเอียด CVE จะเปิด<span data-p="windows mac">ในเบราว์เซอร์ของคุณ</span><span data-p="android">ในเบราว์เซอร์หรือ Play Store</span> เมื่อคุณกดเท่านั้น</p>
<div data-p="windows mac"><h2>สิ่งที่ไม่ได้มาจากโค้ดของเรา</h2><p>หน้าต่างแอพวาดด้วย<span data-p="windows"> WebView2 ของ Microsoft</span><span data-p="mac"> WebKit ของ macOS</span> ซึ่งเป็นส่วนของระบบ มันอาจติดต่อผู้ผลิตเพื่อเรื่องของมันเอง เช่น การอัปเดต เราควบคุมส่วนนี้ไม่ได้ แต่ตั้งให้หน้าต่างเปิดได้เฉพาะหน้าของแอพเอง<span data-p="windows"> ถ้าเครื่องไม่มี WebView2 แอพจะเปิดหน้าดาวน์โหลดของ Microsoft ให้</span></p></div>
<p class="src">ดูในโค้ด: <a data-p="windows mac" href="gh:desktop/src/fetch.rs">fetch.rs</a><a data-p="android" href="gh:android/app/src/main/java/com/ingun/antivirus/Defs.java">Defs.java</a></p>` },
      en: { t: "Where the app connects", s: "The only place it contacts on its own is GitHub, and only to download.", b: `
<h2>What it downloads</h2><p>Every file comes from <a href="${G}/releases">github.com/erkawit/ingun-antivirus/releases</a> over HTTPS. GitHub passes the request on to its own file hosts.</p>${net(1)}
<p data-p="windows mac">If you do not want the app to ask for new versions by itself, turn off <b>Look for new versions automatically</b> in Settings.</p>
<h2>What GitHub sees</h2><p>Your IP address and the program name <code>IngUn-Antivirus</code>, as with any download from a website. Nothing about your files, scan results or the links you check.</p>
<h2>When you press a link</h2><p>News, makers’ update pages and CVE details open in <span data-p="windows mac">your browser</span><span data-p="android">your browser or the Play Store</span>, and only when you press them.</p>
<div data-p="windows mac"><h2>What is not our code</h2><p>The window is drawn by <span data-p="windows">Microsoft’s WebView2</span><span data-p="mac">the WebKit of macOS</span>, a part of the system. It may contact its maker for its own reasons, such as updates. We cannot control that, but the window is set to open only the app’s own page.<span data-p="windows"> If WebView2 is missing, the app opens Microsoft’s download page.</span></p></div>
<p class="src">In the code: <a data-p="windows mac" href="gh:desktop/src/fetch.rs">fetch.rs</a><a data-p="android" href="gh:android/app/src/main/java/com/ingun/antivirus/Defs.java">Defs.java</a></p>` } },
    { id: "stored", g: "what", mood: "open",
      th: { t: "แอพเก็บอะไรไว้ในเครื่อง", s: "ข้อมูลของแอพอยู่ในเครื่องของคุณ เปิดดูและลบได้", b: `
<div data-p="windows mac"><h2>โฟลเดอร์ของแอพ</h2><p><code data-p="windows">%LOCALAPPDATA%\\IngUn Antivirus</code><code data-p="mac">~/Library/Application Support/IngUn Antivirus</code></p>
<ul class="rows"><li><b>settings.json</b><p>ค่าที่ตั้ง และลายนิ้วมือของไฟล์ที่คุณบอกว่าปลอดภัย</p></li><li><b>history.json, last.json</b><p>200 เรื่องล่าสุด เช่น สแกนเมื่อไร เจออะไร ที่ไหน และผลสแกนครั้งล่าสุด</p></li><li><b>quarantine และ quarantine.json</b><p>ไฟล์ที่กักกันไว้ และที่อยู่เดิมของมัน</p></li><li><b>health.json</b><p>ผลตรวจช่องโหว่ของเครื่องนี้</p></li><li><b>defs, update, web</b><p>ฐานข้อมูลภัย ไฟล์อัปเดตที่กำลังดาวน์โหลด และข้อมูลของหน้าต่างแอพ</p></li><li><b>release.json, version.json, seen.json</b><p>รุ่นล่าสุดที่รู้จัก รุ่นที่เปิดครั้งก่อน และรุ่นใหม่ที่เคยบอกคุณแล้ว</p></li><li><b>app.json</b><p>บอก IngUn Browser ว่าแอพอยู่ที่ไหนและเป็นรุ่นอะไร</p></li></ul>
<h2>การเปิดพร้อมเครื่อง</h2><p data-p="windows">แอพเพิ่มรายการชื่อ IngUn Antivirus ใน <code>HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run</code> ดูและปิดได้ในหน้าแอพเริ่มต้นของ Task Manager</p><p data-p="mac">แอพเพิ่มไฟล์ <code>~/Library/LaunchAgents/com.ingun.antivirus.guard.plist</code> ดูและปิดได้ในการตั้งค่าระบบ หน้ารายการเข้าสู่ระบบ</p></div>
<div data-p="android"><h2>ในพื้นที่ของแอพ</h2><p>แอพเก็บค่าที่ตั้ง ผลตรวจครั้งล่าสุด แอพที่คุณบอกว่าปลอดภัย และฐานข้อมูลภัย ไว้ในพื้นที่ส่วนตัวที่ Android กันไม่ให้แอพอื่นอ่าน และปิดการสำรองขึ้นคลาวด์ไว้ เมื่อถอนแอพข้อมูลเหล่านี้จะถูกลบไปด้วย</p></div>` },
      en: { t: "What it keeps on your device", s: "The app’s data stays with you. You can open it and delete it.", b: `
<div data-p="windows mac"><h2>The app’s folder</h2><p><code data-p="windows">%LOCALAPPDATA%\\IngUn Antivirus</code><code data-p="mac">~/Library/Application Support/IngUn Antivirus</code></p>
<ul class="rows"><li><b>settings.json</b><p>Your settings, and the hashes of files you said are fine</p></li><li><b>history.json, last.json</b><p>The latest 200 events, such as when you scanned and what was found where, and the last scan</p></li><li><b>quarantine and quarantine.json</b><p>Quarantined files and where they came from</p></li><li><b>health.json</b><p>What was found when checking this computer for holes</p></li><li><b>defs, update, web</b><p>The definitions, an update being downloaded, and data of the app’s window</p></li><li><b>release.json, version.json, seen.json</b><p>The latest version it knows of, the version you opened last, and the new version it has told you about</p></li><li><b>app.json</b><p>Tells IngUn Browser where the app is and which version it is</p></li></ul>
<h2>Starting with the computer</h2><p data-p="windows">The app adds an entry named IngUn Antivirus under <code>HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run</code>. See it and turn it off under Startup apps in Task Manager.</p><p data-p="mac">The app adds <code>~/Library/LaunchAgents/com.ingun.antivirus.guard.plist</code>. See it and turn it off under Login Items in System Settings.</p></div>
<div data-p="android"><h2>In the app’s own space</h2><p>Settings, the last results, the apps you said are fine and the definitions are kept in private storage that Android does not let other apps read. Cloud backup is off. All of it goes when you uninstall the app.</p></div>` } },
    { id: "permissions", g: "what", mood: "look",
      th: { t: "สิทธิ์ที่แอพใช้", s: "แต่ละสิทธิ์มีไว้ทำอะไร", b: `
<div data-p="windows mac"><h2>สิทธิ์ผู้ใช้ทั่วไป</h2><p>แอพทำงานด้วยสิทธิ์ของคุณ ไม่ใช่ผู้ดูแลระบบ และไม่ติดตั้งไดรเวอร์ จึงอ่านได้เฉพาะไฟล์ที่คุณเปิดได้อยู่แล้ว นี่เป็นเหตุผลที่บางไฟล์ถูกข้ามหรือกักกันไม่ได้</p><p data-p="mac">macOS อาจถามว่าจะให้แอพเข้าถึงดาวน์โหลดหรือเดสก์ท็อปไหม ถ้าไม่อนุญาต แอพจะตรวจโฟลเดอร์นั้นไม่ได้</p>
<h2>สิ่งที่แอพลงมือทำได้</h2><ul><li>ย้ายไฟล์อันตรายไปกักกัน และปิดโปรแกรมที่ทำงานจากไฟล์นั้น</li><li>อ่านรายชื่อโปรแกรมที่ติดตั้งและที่กำลังทำงาน เพื่อเทียบรุ่นและสแกน</li><li>อ่านการตั้งค่าความปลอดภัยของระบบ โดยไม่แก้ไขให้เอง</li></ul></div>
<div data-p="android"><h2>สิทธิ์ทั้งหมดใน Android</h2>${perms(0)}<p>แอพไม่ได้ขอสิทธิ์กล้อง ไมโครโฟน ตำแหน่ง รายชื่อติดต่อ ข้อความ หรือการช่วยเหลือพิเศษ</p><p class="src">ดูในโค้ด: <a href="gh:android/app/src/main/AndroidManifest.xml">AndroidManifest.xml</a></p></div>
<h2>สิ่งที่ IngUn Browser ถามได้</h2><p data-p="windows mac">เบราว์เซอร์อ่านรายชื่อเว็บอันตรายจากโฟลเดอร์ของแอพ และสั่งให้แอพตรวจไฟล์ที่ดาวน์โหลด ทั้งหมดเกิดในเครื่อง ปิดได้ในหน้าตั้งค่า</p><p data-p="android">แอพตอบเฉพาะ IngUn Browser และตัวแอพเอง ให้ได้แค่รายชื่อเว็บอันตรายกับผลตรวจไฟล์ที่ส่งมา ปิดได้ในหน้าอัปเดต</p>` },
      en: { t: "Permissions", s: "What each one is for.", b: `
<div data-p="windows mac"><h2>An ordinary program</h2><p>The app runs with your own rights, not as administrator, and installs no driver. It can read only what you can open. That is also why some files are passed over or cannot be quarantined.</p><p data-p="mac">macOS may ask whether the app can use Downloads or the desktop. If you refuse, it cannot check that folder.</p>
<h2>What it can do</h2><ul><li>Move dangerous files to quarantine and end programs that run from them.</li><li>Read which programs are installed and running, to compare versions and scan them.</li><li>Read the system’s security settings, without changing them for you.</li></ul></div>
<div data-p="android"><h2>Every Android permission</h2>${perms(1)}<p>It does not ask for camera, microphone, location, contacts, messages or accessibility access.</p><p class="src">In the code: <a href="gh:android/app/src/main/AndroidManifest.xml">AndroidManifest.xml</a></p></div>
<h2>What IngUn Browser may ask</h2><p data-p="windows mac">The browser reads the list of dangerous sites in the app’s folder and has the app check downloads. All of it stays on the computer, and you can turn it off in Settings.</p><p data-p="android">The app answers only IngUn Browser and itself, and gives only the list of dangerous sites and the result for a file it was handed. You can turn it off on the updates page.</p>` } },
    { id: "code", g: "check", mood: "open",
      th: { t: "ไฟล์ไหนทำอะไร", s: "ถ้ามีเวลาอ่านแค่ไฟล์เดียว ให้เริ่มจากไฟล์แรก", b: `<h2>แผนที่ซอร์สโค้ด</h2>${map(0)}<p><a class="btn" href="${G}">เปิดโครงการบน GitHub</a></p>` },
      en: { t: "Which file does what", s: "If you only have time for one file, take the first.", b: `<h2>Map of the source</h2>${map(1)}<p><a class="btn" href="${G}">Open the project on GitHub</a></p>` } },
    { id: "verify", g: "check", mood: "wink",
      th: { t: "ตรวจสอบด้วยตัวเอง", s: "มีตั้งแต่วิธีที่ทำได้ในหนึ่งนาที จนถึงวิธีสำหรับคนเขียนโปรแกรม", b: `
<h2>ใครก็ทำได้</h2><ol class="steps"><li><b>ดูว่าโค้ดเปลี่ยนอะไรไปบ้าง</b> เปิด<a href="${G}/commits/a45ba8cb840be1d98dabc72964d9d20866103702">ประวัติการแก้ไข</a> ทุกครั้งมีวันที่และบรรทัดที่เปลี่ยน</li><li><b>ค้นคำในโค้ด</b> เปิด<a href="gh:">โค้ดชุดนี้</a> แล้วกดปุ่ม <b>t</b> เพื่อค้นชื่อไฟล์ หรือดาวน์โหลดมาค้นคำว่า <code>http</code> ในโฟลเดอร์ <span data-p="windows mac"><code>desktop/src</code></span><span data-p="android"><code>android/app/src/main</code></span></li><li><b>ถามในที่สาธารณะ</b> สงสัยบรรทัดไหน เปิดคำถามที่ <a href="${G}/issues">Issues</a> คำตอบจะอยู่ให้คนอื่นอ่านด้วย</li></ol>
<h2>ตรวจตัวติดตั้งที่ดาวน์โหลดมา</h2><p>เมื่อปล่อยรุ่นแรก หน้า <a href="${G}/releases">Releases</a> จะมีไฟล์ <code>update.json</code> ที่บอก SHA-256 ของตัวติดตั้ง ใช้คำสั่งนี้แล้วเทียบให้ตรงกันทุกตัว</p>
<p data-p="windows"><code>Get-FileHash .\\IngUn-Antivirus-Setup-x64.exe</code></p><p data-p="mac"><code>shasum -a 256 IngUn-Antivirus-macOS-universal.dmg</code></p><p data-p="android"><code>sha256sum IngUn-Antivirus-Android.apk</code> บนคอมพิวเตอร์ที่ใช้ดาวน์โหลดไฟล์</p>
<div class="tip"><div><b>SHA-256 บอกอะไร</b>บอกว่าไฟล์ที่ได้ตรงกับไฟล์บน GitHub ไม่ได้ถูกเปลี่ยนระหว่างทาง ส่วนเนื้อในทำอะไร ต้องดูจากโค้ดและขั้นตอนสร้าง</div></div>
<h2>ดูว่าตัวติดตั้งสร้างจากโค้ดนี้จริง</h2><p>เมื่อปล่อยรุ่นแรก ตัวติดตั้งทุกไฟล์จะมีหลักฐานจาก GitHub ว่าสร้างจากโค้ดในโครงการนี้ ติดตั้ง <a href="https://cli.github.com">GitHub CLI</a> แล้วใช้คำสั่งนี้</p>
<p><code>gh attestation verify <span data-p="windows">IngUn-Antivirus-Setup-x64.exe</span><span data-p="mac">IngUn-Antivirus-macOS-universal.dmg</span><span data-p="android">IngUn-Antivirus-Android.apk</span> --repo erkawit/ingun-antivirus</code></p><p>เปิดดู<a href="${G}/actions">บันทึกการสร้าง</a> และ<a href="gh:.github/workflows/build.yml">ขั้นตอนที่ใช้</a>ได้</p>
<h2>ลายเซ็นของอัปเดต</h2><p>แอพที่ติดตั้งแล้วตรวจลายเซ็นให้เองทุกครั้ง คุณไม่ต้องทำอะไร มีกุญแจสองดอกแยกกัน</p><ul><li><b>แอพรุ่นใหม่</b> ใช้กุญแจที่เก็บไว้นอก GitHub คนที่ยึดบัญชี GitHub ได้จึงส่งอัปเดตปลอมให้แอพที่ติดตั้งแล้วไม่ได้</li><li><b>ฐานข้อมูลภัย</b> ใช้กุญแจอีกดอกที่ GitHub Actions ถือไว้ กุญแจนี้ลงลายเซ็นแอพรุ่นใหม่ไม่ได้</li><li>แอพไม่รับรุ่นหรือฐานข้อมูลที่เก่ากว่าที่เคยเห็น</li></ul>
<p class="src">ดูในโค้ด: <a data-p="windows mac" href="gh:desktop/src/signed.rs">signed.rs</a><a data-p="android" href="gh:android/app/src/main/java/com/ingun/antivirus/Signed.java">Signed.java</a></p>
<h2>ดูการเชื่อมต่อตอนแอพทำงาน</h2><p data-p="windows">เปิด Resource Monitor ของ Windows แท็บ Network แล้วกดอัปเดตฐานข้อมูลในแอพ การดาวน์โหลดจะอยู่ในชื่อ <code>curl.exe</code> ถ้าต้องการละเอียดขึ้นใช้ Wireshark</p><p data-p="mac">เปิด Activity Monitor แท็บ Network แล้วกดอัปเดตฐานข้อมูลในแอพ การดาวน์โหลดจะอยู่ในชื่อ <code>curl</code> ถ้าต้องการละเอียดขึ้นใช้ LuLu หรือ Wireshark</p><p data-p="android">ใช้แอพดูการเชื่อมต่อ เช่น PCAPdroid แล้วเลือกดูเฉพาะ IngUn Antivirus</p>
<h2>สร้างเองจากโค้ด</h2><p>วิธีสร้างอยู่ใน <a href="gh:README.md">README</a> คุณจะได้แอพที่มาจากโค้ดที่อ่านเอง แต่ไฟล์อาจไม่เหมือนตัวที่เราปล่อยทุกไบต์ เพราะเรายังไม่ได้ทำให้การสร้างซ้ำได้ผลเหมือนเดิมเป๊ะ</p>` },
      en: { t: "Check it yourself", s: "From a one-minute look to steps for programmers.", b: `
<h2>Anyone can do this</h2><ol class="steps"><li><b>See what changed.</b> Open the <a href="${G}/commits/a45ba8cb840be1d98dabc72964d9d20866103702">history</a>. Every change has a date and the lines it touched.</li><li><b>Search the code.</b> Open <a href="gh:">this code</a> and press <b>t</b> to find a file, or download it and search for <code>http</code> in <span data-p="windows mac"><code>desktop/src</code></span><span data-p="android"><code>android/app/src/main</code></span>.</li><li><b>Ask in public.</b> If a line worries you, open a question under <a href="${G}/issues">Issues</a>. Others can read the answer too.</li></ol>
<h2>Check an installer you downloaded</h2><p>From the first release on, the <a href="${G}/releases">Releases</a> page will have <code>update.json</code> with the SHA-256 of each installer. Run this and compare every character.</p>
<p data-p="windows"><code>Get-FileHash .\\IngUn-Antivirus-Setup-x64.exe</code></p><p data-p="mac"><code>shasum -a 256 IngUn-Antivirus-macOS-universal.dmg</code></p><p data-p="android"><code>sha256sum IngUn-Antivirus-Android.apk</code> on the computer you downloaded it to.</p>
<div class="tip"><div><b>What SHA-256 tells you</b>That your file is the one on GitHub and was not changed on the way. What is inside it, you learn from the code and the build steps.</div></div>
<h2>Check that installers come from this code</h2><p>From the first release on, every installer comes with a proof from GitHub that it was built from the code of this project. Install the <a href="https://cli.github.com">GitHub CLI</a> and run this.</p>
<p><code>gh attestation verify <span data-p="windows">IngUn-Antivirus-Setup-x64.exe</span><span data-p="mac">IngUn-Antivirus-macOS-universal.dmg</span><span data-p="android">IngUn-Antivirus-Android.apk</span> --repo erkawit/ingun-antivirus</code></p><p>You can also read the <a href="${G}/actions">build logs</a> and the <a href="gh:.github/workflows/build.yml">steps</a>.</p>
<h2>The signature of updates</h2><p>An installed app checks signatures every time, with nothing for you to do. There are two separate keys.</p><ul><li><b>New versions</b> need a key that is kept outside GitHub. Someone who took over the GitHub account could not send a false update to installed apps.</li><li><b>Threat definitions</b> need another key, held by GitHub Actions. It cannot sign new versions.</li><li>The app refuses versions and definitions older than those it has seen.</li></ul>
<p class="src">In the code: <a data-p="windows mac" href="gh:desktop/src/signed.rs">signed.rs</a><a data-p="android" href="gh:android/app/src/main/java/com/ingun/antivirus/Signed.java">Signed.java</a></p>
<h2>Watch its connections</h2><p data-p="windows">Open the Network tab of Windows Resource Monitor and update the definitions in the app. The download appears as <code>curl.exe</code>. For more detail, use Wireshark.</p><p data-p="mac">Open the Network tab of Activity Monitor and update the definitions in the app. The download appears as <code>curl</code>. For more detail, use LuLu or Wireshark.</p><p data-p="android">Use an app that shows connections, such as PCAPdroid, and pick IngUn Antivirus.</p>
<h2>Build it yourself</h2><p>The <a href="gh:README.md">README</a> says how. You get an app made from code you have read, though not byte for byte the same file as ours: our builds are not reproducible yet.</p>` } },
    { id: "limits", g: "check", mood: "wow",
      th: { t: "ข้อจำกัดที่เราบอกตรง ๆ", s: "การเปิดโค้ดช่วยให้ตรวจได้ แต่ไม่ได้แปลว่าไม่มีข้อผิดพลาด", b: `
<h2>เรื่องความเชื่อถือ</h2><ul><li>ยังไม่มีบริษัทหรือผู้เชี่ยวชาญภายนอกตรวจสอบโค้ดชุดนี้</li><li>ตัวติดตั้งยังไม่ได้ลงลายเซ็นดิจิทัลของผู้พัฒนาบน Windows และ macOS ระบบจึงเตือนเมื่อเปิดครั้งแรก</li><li>การดาวน์โหลดครั้งแรกยังเสี่ยงกว่าการอัปเดต ถ้าหน้าดาวน์โหลดหรือบัญชี GitHub ถูกยึด ผู้ยึดอาจวางไฟล์ปลอมได้ SHA-256 ช่วยเรื่องนี้ไม่ได้เพราะประกาศอยู่ที่เดียวกัน ส่วน<a href="#verify">หลักฐานการสร้างจาก GitHub</a> ช่วยได้เฉพาะคนที่ตรวจ</li><li>คนที่ยึดบัญชี GitHub ได้อาจส่งฐานข้อมูลผิด ๆ ทำให้แอพพลาดภัยหรือเตือนผิด แต่ฐานข้อมูลสั่งให้เครื่องคุณรันโปรแกรมไม่ได้</li><li>ในโค้ดชุดที่อ้างอิงยังไม่ได้ใส่กุญแจสำหรับตรวจลายเซ็น ขั้นตอนปล่อยรุ่นจะหยุดเองจนกว่าจะใส่ครบ จึงยังไม่มีรุ่นให้ดาวน์โหลด</li></ul>
<h2>เรื่องการป้องกัน</h2><ul><li data-p="windows mac">มัลแวร์ที่ทำงานในเครื่องด้วยสิทธิ์เดียวกับคุณแล้ว ปิดหรือแก้แอพนี้ได้</li><li>ไม่มีโปรแกรมใดรู้จักมัลแวร์ครบทุกตัว เปิดการป้องกันของระบบไว้คู่กันเสมอ</li><li data-p="windows mac">แอพตรวจหลังไฟล์ถูกบันทึก ไม่ได้ขวางในระดับลึกของระบบ</li><li data-p="windows mac">ไฟล์กักกันถูกพรางให้เปิดไม่ได้ แม้ในแอพจะใช้คำว่าเข้ารหัส แต่ไม่ใช่การเข้ารหัสเพื่อเก็บความลับ คนที่เข้าถึงเครื่องคุณแปลงกลับได้</li><li data-p="android">Android ไม่ให้แอพนี้ลบแอพอื่นหรือตรวจไฟล์ทุกไฟล์เอง</li></ul>
<h2>พบช่องโหว่ในแอพของเรา</h2><p>ถ้าเป็นเรื่องที่คนร้ายนำไปใช้ได้ อย่าเพิ่งเขียนรายละเอียดในที่สาธารณะ ให้ใช้<a href="${G}/security/advisories/new">แบบฟอร์มแจ้งแบบส่วนตัวบน GitHub</a> ซึ่งเห็นเฉพาะผู้ดูแลโครงการ ต้องมีบัญชี GitHub</p>` },
      en: { t: "Limits, plainly stated", s: "Open code can be checked. That does not mean it has no mistakes.", b: `
<h2>About trust</h2><ul><li>No outside company or expert has audited this code yet.</li><li>The installers carry no developer signature on Windows and macOS yet, so the system warns at the first start.</li><li>The first download is riskier than updates. Someone who took over the download page or the GitHub account could put a false file there. SHA-256 would not help, because it is announced in the same place. The <a href="#verify">proof of origin from GitHub</a> helps only those who check it.</li><li>Someone who took over the GitHub account could send false definitions, so that the app misses threats or warns about harmless files. Definitions cannot make your device run a program.</li><li>The code cited here does not contain the keys for checking signatures yet. The release steps stop until they are there, so there is no version to download.</li></ul>
<h2>About protection</h2><ul><li data-p="windows mac">Malware that already runs with your rights can stop or change the app.</li><li>No program knows all malware. Always keep the protection of your system on as well.</li><li data-p="windows mac">The app checks files after they are saved. It does not block them deep in the system.</li><li data-p="windows mac">Quarantined files are masked so that they cannot run. That is not encryption for keeping secrets: someone with access to your computer could turn them back.</li><li data-p="android">Android does not let this app remove others or check every file by itself.</li></ul>
<h2>Found a hole in our app?</h2><p>If criminals could use it, do not write the details in public. Use the <a href="${G}/security/advisories/new">private report form on GitHub</a>, which only the maintainers can see. You need a GitHub account.</p>` } },
    { id: "site", g: "check", mood: "happy",
      th: { t: "แล้วเว็บไซต์นี้ล่ะ", s: "เว็บนี้อยู่ใน GitHub ชุดเดียวกัน", b: `
<h2>เว็บนี้เก็บอะไร</h2><ul><li>ไม่มีคุกกี้ ไม่มีโฆษณา และไม่มีตัวเก็บสถิติในหน้าเว็บ</li><li>เก็บภาษา โทนสี อุปกรณ์ที่เลือก และบทที่อ่านแล้ว ไว้ในเบราว์เซอร์ของคุณ</li><li>คำที่คุณค้นในคลังความรู้ถูกค้นในเบราว์เซอร์ ไม่ได้ส่งมาที่เรา</li><li>Vercel ผู้ให้บริการโฮสต์ เห็นหมายเลข IP และหน้าที่ขอ เหมือนโฮสต์ทั่วไป</li></ul>
<p>ดูโค้ดของเว็บได้ที่ <a href="${G}/tree/main/website">โฟลเดอร์ website</a></p>` },
      en: { t: "And this website?", s: "It lives in the same GitHub project.", b: `
<h2>What this site keeps</h2><ul><li>No cookies, no ads and no analytics in its pages.</li><li>Your language, theme, chosen device and chapters read are kept in your own browser.</li><li>What you search for in the knowledge base is searched in your browser and not sent to us.</li><li>Vercel, which hosts the site, sees your IP address and the pages you ask for, as any host does.</li></ul>
<p>The code of the site is in the <a href="${G}/tree/main/website">website folder</a>.</p>` } }
  ],
  widgets: {}
};
}
