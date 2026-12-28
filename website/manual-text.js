// The guide. Texts describe the app at `commit`. Words in {{ }} are labels of the app, spelled as in the app.
{
const R = window.RELEASE, READY = ["windows", "mac", "android"].some(k => R[k].url);
window.BOOK = {
  id: "manual", title: ["คู่มือใช้งาน IngUn Antivirus", "IngUn Antivirus user guide"], search: ["ค้นหาในคู่มือ", "Search the guide"],
  start: ["install", "เริ่มจากติดตั้งแอพ", "Start with installing"], devices: true, ticks: true, commit: "518884ad3a30ec3c5fcffec33dc9a07ca2f75e48",
  TITLES: { spot: ["ลองเล่น: ไฟล์ไหนไม่ควรเปิด", "Try it: which file should you not open?"], box: ["ลองเล่น: เจอไฟล์อันตรายแล้วทำอะไรต่อ", "Try it: a threat was found, what now?"] },
  JOBS: {
    install: `<path d="M626 440V690M520 590 626 696 732 590M500 790H752"/>`,
    scan: `<circle cx="590" cy="570" r="120"/><path d="M680 660 780 760"/>`,
    results: `<path d="M626 440 800 750H452ZM626 550V640M626 700V702"/>`,
    guard: `<path d="M420 600Q626 390 832 600 626 810 420 600Z"/><circle cx="626" cy="600" r="50"/>`,
    quarantine: `<rect x="450" y="560" width="352" height="230" rx="30"/><path d="M530 560V510A96 96 0 0 1 722 510V560M626 650V700"/>`,
    holes: `<path d="M626 430V540M626 660V790M430 610H540M712 610H822"/><circle cx="626" cy="610" r="130"/>`,
    links: `<path d="M580 660 700 540M560 560 510 610A95 95 0 0 0 645 745L690 700M590 500 640 455A95 95 0 0 1 775 590L725 640"/>`,
    update: `<path d="M790 600A164 164 0 0 1 480 675M462 600A164 164 0 0 1 772 525M780 430V530H680M472 770V670H572"/>`
  },
  GROUPS: [{ id: "start", th: "เริ่มต้น", en: "Getting started" }, { id: "use", th: "ใช้งานทุกวัน", en: "Every day" }, { id: "more", th: "ดูแลและแก้ปัญหา", en: "Upkeep and help" }],
  PAGES: [
    { id: "home", g: "start", mood: "happy",
      th: { t: "หน้าแรก", h: "คู่มือใช้งาน IngUn Antivirus", s: "อ่านทีละบทสั้น ๆ เลือกอุปกรณ์ของคุณ แล้วคู่มือจะแสดงเฉพาะเรื่องที่ใช้กับเครื่องนั้น", b: `
${READY ? "" : `<div class="warn"><div><b>แอพยังอยู่ระหว่างทดสอบ</b>คู่มือนี้เขียนตามรุ่นที่กำลังทดสอบ ยังไม่เปิดให้ดาวน์โหลด ปุ่มบางปุ่มอาจเปลี่ยนไปในรุ่นที่ปล่อยจริง และเราจะแก้คู่มือตาม</div></div>`}
<h2>อยากทำอะไร</h2>
<div data-cards="install scan results guard quarantine holes links update"></div>
<h2>ถ้ามีเวลาแค่หนึ่งนาที</h2>
<ol class="steps">
<li data-p="windows mac linux">เปิดแอพ แล้วกด {{สแกนด่วน}} หนึ่งครั้ง</li><li data-p="android">เปิดแอพ แล้วกด {{ตรวจทั้งเครื่อง}} หนึ่งครั้ง</li>
<li>ถ้าเจอรายการที่ติดป้าย {{อันตราย}} ให้กด <span data-p="windows mac linux">{{ย้ายไปกักกัน}}</span><span data-p="android">{{กักกัน}} หรือ {{ถอนการติดตั้ง}} ถ้าเป็นแอพ</span></li>
<li>เปิดหน้า {{ช่องโหว่}} แล้วอัปเดตโปรแกรมที่แอพบอก</li>
</ol>
<p data-p="windows mac linux">หลังจากนั้นแอพเฝ้าไฟล์ใหม่ ตรวจไดรฟ์ที่เสียบ และสแกนด่วนให้ทุกสัปดาห์เอง คุณไม่ต้องเปิดหน้าต่างค้างไว้</p><p data-p="android">หลังจากนั้นแอพจะตรวจแอพที่ติดตั้งใหม่ ไฟล์ที่ดาวน์โหลด และไดรฟ์ที่เสียบให้เอง และแจ้งเตือนถ้าเจออะไร</p>
<div class="tip"><div><b>อยากรู้จักภัยมากกว่าวิธีกดปุ่ม</b><a href="/library">คลังความรู้</a>รวมช่องโหว่และมัลแวร์ที่เพิ่งพบ พร้อมวิธีสังเกตและรับมือ</div></div>` },
      en: { t: "Welcome", h: "IngUn Antivirus user guide", s: "Short chapters. Pick your device and the guide shows only what applies to it.", b: `
${READY ? "" : `<div class="warn"><div><b>The app is still being tested</b>This guide describes the version in testing. It cannot be downloaded yet. Some buttons may change in the released version, and we will update the guide with them.</div></div>`}
<h2>What do you want to do?</h2>
<div data-cards="install scan results guard quarantine holes links update"></div>
<h2>If you only have a minute</h2>
<ol class="steps">
<li data-p="windows mac linux">Open the app and press {{Quick scan}} once.</li><li data-p="android">Open the app and press {{Scan the phone}} once.</li>
<li>If something is marked {{Threat}}, press <span data-p="windows mac linux">{{Quarantine}}</span><span data-p="android">{{Quarantine}}, or {{Uninstall}} if it is an app</span>.</li>
<li>Open <span data-p="windows mac linux">{{Vulnerabilities}}</span><span data-p="android">{{Security}}</span> and update the programs it lists.</li>
</ol>
<p data-p="windows mac linux">From then on the app watches new files, checks drives you plug in and runs a quick scan every week by itself. You do not need to keep its window open.</p><p data-p="android">From then on the app checks newly installed apps, new downloads and drives you plug in, and notifies you if it finds something.</p>
<div class="tip"><div><b>More curious about the threats than the buttons?</b>The <a href="/library">knowledge base</a> gathers recently found security holes and malware, how to notice them and what to do.</div></div>` } },

    { id: "install", g: "start", mood: "open",
      th: { t: "ติดตั้งและเปิดครั้งแรก", s: "ดาวน์โหลดจากหน้าเว็บนี้หรือ GitHub ของโครงการเท่านั้น", b: `
<h2>ก่อนติดตั้ง</h2>
<ul><li data-p="windows">ต้องเป็น Windows 10 รุ่น 1809 ขึ้นไป แบบ 64 บิต</li><li data-p="mac">ต้องเป็น macOS 12 ขึ้นไป ใช้ได้ทั้งชิป Apple และ Intel</li><li data-p="linux">ต้องเป็น Ubuntu 22.04, Debian 12, Fedora 36 ขึ้นไป หรือระบบอื่นที่มี WebKitGTK 4.1 เช่น Arch ใช้ได้ทั้งชิป Intel, AMD และ ARM</li><li data-p="android">ต้องเป็น Android 8 ขึ้นไป</li><li>ไม่ต้องสมัครสมาชิก และไม่ต้องกรอกอีเมล</li><li><span data-p="windows">เปิด Microsoft Defender</span><span data-p="mac">เปิดระบบป้องกันของ macOS</span><span data-p="linux">เปิดไฟร์วอลล์ และ AppArmor หรือ SELinux</span><span data-p="android">เปิด Google Play Protect</span> ไว้ตามเดิม แอพนี้ทำงานเสริมกัน ไม่ได้มาแทน</li></ul>
<h2>ติดตั้ง</h2>
<figure class="pic" data-p="windows mac" data-shot="setup" data-alt="หน้าแรกของตัวติดตั้งบน Windows บน Mac ไม่มีปุ่มตัวเลือก"></figure>
<ol class="steps">
<li>เปิด<a href="/#download">หน้าดาวน์โหลด</a>แล้วเลือกอุปกรณ์ของคุณ</li>
<li data-p="windows">เปิดไฟล์ <code>IngUn-Antivirus-Setup-x64.exe</code> แล้วกด {{ติดตั้ง}} ครั้งเดียว ถ้าอยากเปลี่ยนโฟลเดอร์ ไม่วางทางลัด หรือติดตั้งให้ทุกคนที่ใช้เครื่องนี้ ให้กด {{ตัวเลือก}} ก่อน</li>
<li data-p="windows">ถ้า Windows เตือนว่าไม่รู้จักผู้พัฒนา ให้ตรวจก่อนว่าไฟล์มาจากหน้านี้จริง แล้วกด <b>ข้อมูลเพิ่มเติม</b> และ <b>เรียกใช้ต่อไป</b></li>
<li data-p="mac">เปิดไฟล์ <code>IngUn-Antivirus-macOS-universal.dmg</code> แล้วดับเบิลคลิกไอคอน IngUn Antivirus ในหน้าต่างที่เปิดขึ้นมา</li>
<li data-p="mac">ครั้งแรก macOS จะไม่ยอมเปิด ให้ไปที่ <b>การตั้งค่าระบบ</b> แล้ว <b>ความเป็นส่วนตัวและความปลอดภัย</b> เลื่อนลงมากด <b>เปิดต่อไป</b> (Open Anyway) แล้วดับเบิลคลิกไอคอนอีกครั้ง</li>
<li data-p="mac">กด {{ติดตั้ง}} แอพจะย้ายตัวเองไปที่ Applications ให้ ไม่ต้องลาก</li>
<li data-p="windows mac">ระบบจะถามสิทธิ์ผู้ดูแลหนึ่งครั้ง เพื่อให้แอพกักกันและลบไฟล์อันตรายได้ทุกโฟลเดอร์ ถ้าไม่อนุญาต การติดตั้งยังไปต่อ และอนุญาตทีหลังได้ในหน้า {{ตั้งค่า}}</li>
<li data-p="linux">ทำตามระบบที่คุณใช้เพียงข้อเดียว<br><b>Ubuntu, Debian, Mint:</b><br>ดาวน์โหลด <code>.deb</code> แล้วเปิดเทอร์มินัลในโฟลเดอร์นั้น ใช้คำสั่ง <code>sudo apt install ./IngUn-Antivirus-Linux-x64.deb</code><br><b>Fedora:</b><br>ดาวน์โหลด <code>.rpm</code> แล้วใช้คำสั่ง <code>sudo dnf install ./IngUn-Antivirus-Linux-x64.rpm</code><br><b>Arch และระบบอื่น:</b><br>แตกไฟล์ <code>.tar.gz</code> แล้วใช้คำสั่ง <code>./install.sh</code> ในโฟลเดอร์ที่ได้ แบบนี้ติดตั้งเฉพาะผู้ใช้ของคุณและไม่ต้องใช้ sudo</li>
<li data-p="linux">ถ้าเครื่องใช้ชิป ARM ให้เลือกไฟล์ที่ชื่อมี <code>arm64</code> แล้วเปลี่ยนชื่อในคำสั่งให้ตรงกัน</li>
<li data-p="linux">เปิด IngUn Antivirus จากเมนูแอพของเครื่อง</li>
<li data-p="windows mac">เสร็จแล้วกด {{เปิด IngUn Antivirus}} ตัวติดตั้งใช้ภาษาตามเครื่องของคุณ</li>
<li data-p="android">เปิดไฟล์ <code>IngUn-Antivirus-Android.apk</code> ถ้าเครื่องถาม ให้อนุญาตการติดตั้งจากเบราว์เซอร์ที่ใช้ดาวน์โหลด แล้วปิดสิทธิ์นั้นหลังติดตั้งเสร็จ</li>
<li data-p="android">เมื่อแอพขอส่งการแจ้งเตือน ให้กดอนุญาต เพื่อให้แอพเตือนเมื่อเจอภัย</li>
<li data-p="android">ที่ {{ให้แอปอ่านไฟล์ก่อน}} กดอนุญาต เพื่อให้แอพตรวจไฟล์ในเครื่อง การ์ดความจำ และแฟลชไดรฟ์ ถ้าไม่อนุญาต แอพยังตรวจแอพที่ติดตั้งและลิงก์ได้</li>
</ol>
<div class="warn" data-p="windows mac android"><div><b>ทำไมเครื่องถึงเตือน</b><span data-p="windows mac">ตัวติดตั้งยังไม่ได้ลงลายเซ็นดิจิทัลแบบเสียเงินของผู้พัฒนา ระบบจึงยังไม่รู้จักเรา</span><span data-p="android">Android เตือนทุกแอพที่ไม่ได้มาจาก Play Store</span> วิธีตรวจว่าไฟล์เป็นของจริงอยู่ที่หน้า<a href="/source#verify">ตรวจสอบด้วยตัวเอง</a></div></div>
<div data-p="windows"><h2>แบบไม่ต้องติดตั้ง</h2><p>ไฟล์ <code>IngUn-Antivirus-Portable-x64.exe</code> เปิดใช้ได้ทันที แต่จะไม่มีเมนูคลิกขวา</p></div>
<h2>ถอนการติดตั้ง</h2>
<p data-p="windows">ไปที่ตั้งค่าของ Windows แล้วเปิดหน้าแอพที่ติดตั้ง เลือก IngUn Antivirus แล้วกดถอนการติดตั้ง ไฟล์ที่กักกันไว้และค่าที่ตั้งจะยังอยู่ใน <code>%LOCALAPPDATA%\\IngUn Antivirus</code> เผื่อคุณต้องการไฟล์คืน ถ้าไม่ต้องการแล้วลบโฟลเดอร์นี้ได้เลย ระบบอาจถามสิทธิ์ผู้ดูแลอีกครั้งเพื่อเอาตัวช่วยลบไฟล์ออก</p>
<p data-p="mac">ในหน้าตั้งค่า ปิด {{เฝ้าระวังไฟล์ใหม่}} และกด {{ยกเลิกสิทธิ์}} ก่อน แล้วลากแอพไปถังขยะ ไฟล์ที่กักกันไว้และค่าที่ตั้งยังอยู่ใน <code>~/Library/Application Support/IngUn Antivirus</code> ลบโฟลเดอร์นี้ได้ถ้าไม่ต้องการแล้ว</p>
<p data-p="linux">ใช้คำสั่ง <code>sudo apt remove ingun-antivirus</code> หรือ <code>sudo dnf remove ingun-antivirus</code> ถ้าติดตั้งจาก <code>.tar.gz</code> ใช้ <code>./install.sh --remove</code> ไฟล์ที่กักกันไว้และค่าที่ตั้งยังอยู่ใน <code>~/.local/share/IngUn Antivirus</code> ลบโฟลเดอร์นี้ได้ถ้าไม่ต้องการแล้ว</p>
<p data-p="android">กดไอคอนแอพค้างไว้ แล้วเลือกถอนการติดตั้ง ข้อมูลของแอพและไฟล์ที่กักกันไว้จะถูกลบไปด้วย</p>` },
      en: { t: "Install and first start", s: "Download it only from this website or the project’s GitHub page.", b: `
<h2>Before you install</h2>
<ul><li data-p="windows">You need Windows 10 version 1809 or later, 64-bit.</li><li data-p="mac">You need macOS 12 or later, on Apple silicon or Intel.</li><li data-p="linux">You need Ubuntu 22.04, Debian 12, Fedora 36 or later, or another system with WebKitGTK 4.1, such as Arch. Intel, AMD and ARM processors all work.</li><li data-p="android">You need Android 8 or later.</li><li>There is no account to create and no email to enter.</li><li>Leave <span data-p="windows">Microsoft Defender</span><span data-p="mac">the protection of macOS</span><span data-p="linux">the firewall and AppArmor or SELinux</span><span data-p="android">Google Play Protect</span> on. This app adds to it and does not replace it.</li></ul>
<h2>Install</h2>
<figure class="pic" data-p="windows mac" data-shot="setup" data-alt="The first screen of the installer on Windows. On a Mac there is no Options button"></figure>
<ol class="steps">
<li>Open the <a href="/#download">download page</a> and choose your device.</li>
<li data-p="windows">Open <code>IngUn-Antivirus-Setup-x64.exe</code> and press {{Install}} once. To change the folder, leave out the shortcut or install for everyone who uses the computer, press {{Options}} first.</li>
<li data-p="windows">If Windows says it does not know the developer, first make sure that the file came from this page. Then press <b>More info</b> and <b>Run anyway</b>.</li>
<li data-p="mac">Open <code>IngUn-Antivirus-macOS-universal.dmg</code> and double-click the IngUn Antivirus icon in the window that opens.</li>
<li data-p="mac">macOS will refuse to open it the first time. Go to <b>System Settings</b>, then <b>Privacy &amp; Security</b>, scroll down and press <b>Open Anyway</b>. Then double-click the icon again.</li>
<li data-p="mac">Press {{Install}}. The app puts itself in Applications, so there is nothing to drag.</li>
<li data-p="windows mac">The system asks once for administrator rights, so that threats in every folder can be quarantined and deleted. If you refuse, the installation still goes on, and you can allow it later in {{Settings}}.</li>
<li data-p="linux">Follow the one line for your system.<br><b>Ubuntu, Debian, Mint:</b><br>download the <code>.deb</code>, open a terminal in that folder and run <code>sudo apt install ./IngUn-Antivirus-Linux-x64.deb</code><br><b>Fedora:</b><br>download the <code>.rpm</code> and run <code>sudo dnf install ./IngUn-Antivirus-Linux-x64.rpm</code><br><b>Arch and others:</b><br>unpack the <code>.tar.gz</code> and run <code>./install.sh</code> in the folder you get. This installs it for your user only and needs no sudo.</li>
<li data-p="linux">On an ARM processor, take the file with <code>arm64</code> in its name and change the name in the command to match.</li>
<li data-p="linux">Start IngUn Antivirus from the menu of your desktop.</li>
<li data-p="windows mac">When it is done, press {{Open IngUn Antivirus}}. The installer uses the language of your computer.</li>
<li data-p="android">Open <code>IngUn-Antivirus-Android.apk</code>. If asked, allow installs from the browser you used, and turn that permission off again afterwards.</li>
<li data-p="android">Allow notifications when the app asks, so that it can warn you.</li>
<li data-p="android">Under {{Let the app read files}}, allow it, so that the app can check the phone, memory cards and USB drives. Without it, the app still checks installed apps and links.</li>
</ol>
<div class="warn" data-p="windows mac android"><div><b>Why does my device warn me?</b><span data-p="windows mac">The installer does not carry a paid developer signature yet, so the system does not know us.</span><span data-p="android">Android warns about every app that does not come from the Play Store.</span> See <a href="/source#verify">check it yourself</a> for how to tell that a file is genuine.</div></div>
<div data-p="windows"><h2>Without installing</h2><p><code>IngUn-Antivirus-Portable-x64.exe</code> runs right away, but without the right-click menu.</p></div>
<h2>Remove the app</h2>
<p data-p="windows">Open the list of installed apps in Windows settings, choose IngUn Antivirus and uninstall. Quarantined files and your settings stay in <code>%LOCALAPPDATA%\\IngUn Antivirus</code> in case you want a file back. Delete that folder if you do not. The system may ask for administrator rights once more, to take away the helper that deletes threats.</p>
<p data-p="mac">First turn off {{Watch for new files}} and press {{Take back}} in Settings, then drag the app to the Trash. Quarantined files and your settings stay in <code>~/Library/Application Support/IngUn Antivirus</code>. Delete that folder if you no longer want them.</p>
<p data-p="linux">Run <code>sudo apt remove ingun-antivirus</code> or <code>sudo dnf remove ingun-antivirus</code>. If you installed from the <code>.tar.gz</code>, run <code>./install.sh --remove</code>. Quarantined files and your settings stay in <code>~/.local/share/IngUn Antivirus</code>. Delete that folder if you no longer want them.</p>
<p data-p="android">Hold the app icon and choose uninstall. The app’s data and everything in quarantine go with it.</p>` } },

    { id: "overview", g: "start", mood: "happy",
      th: { t: "รู้จักหน้าภาพรวม", s: "หน้าแรกของแอพตอบคำถามเดียว คือตอนนี้เครื่องโอเคไหม", b: `
<div data-p="windows mac linux"><h2>แต่ละส่วนคืออะไร</h2><div data-w="tour"></div></div>
<figure class="pic" data-p="android" data-shot="home" data-alt="หน้าภาพรวมหลังตรวจเครื่องแล้ว (ข้อมูลตัวอย่าง)"></figure>
<div data-p="android"><h2>ห้าแท็บของแอพ</h2><ul><li>{{ภาพรวม}} บอกสถานะเครื่อง ตรวจทั้งเครื่อง และตรวจลิงก์</li><li>{{ตรวจไฟล์}} เลือกตรวจเครื่อง การ์ดความจำ แฟลชไดรฟ์ หรือไฟล์เดียว</li><li>{{ช่องโหว่}} ดูว่าระบบและแอพในเครื่องมีเรื่องที่ควรแก้ไหม</li><li>{{ข่าวไอที}} หัวข้อข่าวความปลอดภัย</li><li>{{เพิ่มเติม}} ประวัติ ที่กักกัน อัปเดต และตั้งค่า</li></ul></div>
<h2>ข้อความใหญ่บอกอะไร</h2>
<ul data-p="windows mac linux"><li>{{เครื่องของคุณปลอดภัย}} ไม่มีเรื่องค้าง และกำลังเฝ้าระวังไฟล์ใหม่</li><li>{{ยังไม่เคยสแกนเครื่องนี้}} กด {{สแกนด่วน}} หนึ่งครั้งเพื่อเริ่ม</li><li>{{การเฝ้าระวังปิดอยู่}} ไฟล์ใหม่จะไม่ถูกตรวจ กด {{เปิดการเฝ้าระวัง}}</li><li>{{พบไฟล์ที่ยังไม่ได้จัดการ}} มีไฟล์รอให้คุณเลือกว่าจะกักกัน ลบ หรือบอกว่าปลอดภัย รายการอยู่ด้านล่างข้อความนี้</li><li>{{มีเรื่องที่ควรแก้ไข}} มีโปรแกรมหรือระบบที่มีช่องโหว่ กด {{ดูรายละเอียด}}</li></ul>
<ul data-p="android"><li>{{ยังไม่เคยตรวจ}} กด {{ตรวจทั้งเครื่อง}} หนึ่งครั้งเพื่อเริ่ม</li><li>{{ไม่พบภัยคุกคาม}} สิ่งที่ตรวจแล้วไม่ตรงกับสิ่งอันตรายที่แอพรู้จัก</li><li>{{พบสิ่งที่ต้องดู}} ถ้าเป็นไฟล์ให้กด {{ดูรายการ}} ถ้าเป็นแอพให้เลื่อนลงมาดูทีละรายการ</li></ul>
<div class="tip"><div><b>คำว่าปลอดภัยหมายถึงอะไร</b>หมายถึงไม่เจอสิ่งที่แอพรู้จัก ไม่มีโปรแกรมไหนรู้จักมัลแวร์ครบทุกตัว จึงยังควรระวังก่อนเปิดไฟล์แปลก ๆ</div></div>` },
      en: { t: "The overview", s: "The first page answers one question: is this device all right?", b: `
<div data-p="windows mac linux"><h2>What each part is</h2><div data-w="tour"></div></div>
<figure class="pic" data-p="android" data-shot="home" data-alt="The overview after a scan (sample data)"></figure>
<div data-p="android"><h2>Five tabs</h2><ul><li>{{Overview}} shows how the phone is, scans all of it and checks links.</li><li>{{Files}} checks the phone, a memory card, a USB drive or a single file.</li><li>{{Security}} shows what to fix in the system and your apps.</li><li>{{News}} has headlines.</li><li>{{More}} has the history, quarantine, updates and settings.</li></ul></div>
<h2>What the large text means</h2>
<ul data-p="windows mac linux"><li>{{Your computer is protected}}: nothing is waiting and new files are being watched.</li><li>{{Not scanned yet}}: press {{Quick scan}} once to begin.</li><li>{{Protection is off}}: new files are not checked. Press {{Turn on protection}}.</li><li>{{Some files need your decision}}: quarantine or delete them, or say that they are fine. They are listed below this text.</li><li>{{Some things need attention}}: a program or the system has a security hole. Press {{See details}}.</li></ul>
<ul data-p="android"><li>{{Not checked yet}}: press {{Scan the phone}} once to begin.</li><li>{{No threats found}}: nothing matched what the app knows to be dangerous.</li><li>{{things to look at}}: for files, press {{Take a look}}; for apps, scroll down and go through the list.</li></ul>
<div class="tip"><div><b>What does “protected” mean?</b>It means that nothing known was found. No program knows all malware, so stay careful with files you did not expect.</div></div>` } },

    { id: "scan", g: "use", mood: "look",
      th: { t: "สแกน", s: "ตรวจเมื่อไรก็ได้ ผลสแกนจะแสดงให้ดูก่อน แอพไม่ลบอะไรเอง", b: `
<div data-p="windows mac linux"><h2>เลือกแบบสแกน</h2>
<figure class="pic" data-shot="scan" data-alt="หน้าสแกน"></figure>
<div class="wide"><table><tr><th>แบบ</th><th class="l">ตรวจอะไร</th></tr><tr><td><b>สแกนด่วน</b></td><td class="l">ดาวน์โหลด เดสก์ท็อป โฟลเดอร์ชั่วคราว โปรแกรมที่ทำงานอยู่ และโปรแกรมที่เปิดพร้อมเครื่อง เหมาะกับการตรวจประจำ</td></tr><tr><td><b>สแกนทั้งเครื่อง</b></td><td class="l">ทุกไฟล์ที่อาจเป็นอันตรายในทุกไดรฟ์ ใช้เวลานานกว่า ทำตอนพักเครื่องได้</td></tr><tr><td><b>เลือกไฟล์ หรือ เลือกโฟลเดอร์</b></td><td class="l">ตรวจเฉพาะที่คุณเลือก เหมาะกับไฟล์ที่เพิ่งได้รับ</td></tr><tr><td><b>สแกนไดรฟ์นี้</b></td><td class="l">ทั้งไดรฟ์ที่คุณเลือกในรายการ {{ไดรฟ์และอุปกรณ์}} ซึ่งบอกพื้นที่ว่างและผลสแกนครั้งก่อนด้วย</td></tr></table></div>
<h2>ทางลัด</h2>
<ul><li>ลากไฟล์หรือโฟลเดอร์มาวางบนหน้าต่างแอพ</li><li data-p="windows">คลิกขวาที่ไฟล์หรือโฟลเดอร์ แล้วเลือก {{สแกนด้วย IngUn Antivirus}} ใน Windows 11 คำสั่งนี้อยู่ใน <b>แสดงตัวเลือกเพิ่มเติม</b></li><li data-p="windows">คลิกขวาที่ไดรฟ์ แล้วเลือก {{สแกนไดรฟ์นี้เลยด้วย IngUn Antivirus}} หรือคลิกขวาที่พื้นที่ว่างของเดสก์ท็อป แล้วเลือก {{สแกนเครื่องนี้เลยด้วย IngUn Antivirus}} เพื่อเริ่มสแกนด่วน</li><li data-p="linux">คลิกขวาที่ไฟล์หรือโฟลเดอร์ใน Dolphin หรือ Nemo แล้วเลือกสแกนด้วย IngUn Antivirus ส่วน Files ของ GNOME ต้องติดตั้ง <code>python3-nautilus</code> ก่อน</li><li data-p="linux">คลิกขวาที่ไอคอนแอพในเมนูของเครื่อง แล้วเลือก {{สแกนเลย}} หรือ {{สแกนไดรฟ์}}</li><li data-p="windows mac">คลิกไอคอน IngUn บน<span data-p="windows">ทาสก์บาร์ข้างนาฬิกา</span><span data-p="mac">แถบเมนูด้านบน</span> แล้วเลือก {{สแกนด่วน}}</li></ul>
<h2>สิ่งที่สแกนไม่ตรวจ</h2>
<ul><li>ไฟล์ที่ใหญ่กว่า 300 MB</li><li>ไฟล์ที่อยู่ในไฟล์บีบอัดแบบอื่นนอกจาก ZIP เช่น RAR หรือ 7z ให้แตกไฟล์ก่อนแล้วค่อยตรวจ</li><li>รูปภาพ เพลง และวิดีโอ จะถูกข้ามเพื่อความเร็ว</li><li>ไฟล์ที่ระบบไม่ยอมให้เปิดอ่าน แอพจะบอกจำนวนที่ข้ามไว้ในผลสแกน</li></ul></div>
<div data-p="android"><h2>ตรวจทั้งเครื่อง</h2><p>กด {{ตรวจทั้งเครื่อง}} ในหน้าภาพรวม แอพจะตรวจแอพที่ติดตั้งก่อน แล้วตรวจไฟล์ในเครื่องต่อถ้าคุณอนุญาตให้อ่านไฟล์ไว้ ใช้เครื่องต่อได้ระหว่างตรวจ</p><p>ส่วนที่ตรวจแอพจะเทียบแอพทั้งหมดกับรายชื่อแอพอันตรายและแอพสอดแนม และดูว่ามีแอพนอกร้านที่ควบคุมหน้าจอได้หรือไม่ ซึ่งเป็นวิธีที่แอพดูดเงินใช้</p>
<h2>ตรวจการ์ดหรือแฟลชไดรฟ์</h2><p>เปิดแท็บ {{ตรวจไฟล์}} การ์ดความจำและแฟลชไดรฟ์ที่เสียบไว้จะอยู่ในรายการ กด {{ตรวจ}} ข้างชื่อที่ต้องการ</p>
<figure class="pic" data-p="android" data-shot="scan" data-alt="แท็บตรวจไฟล์ (ข้อมูลตัวอย่าง)"></figure>
<h2>ตรวจไฟล์เดียว</h2><ol class="steps"><li>ในแท็บเดียวกัน กด {{เลือก}} ที่ {{ตรวจไฟล์เดียว}} แล้วเลือกไฟล์ที่ได้รับมา</li><li>หรือกดแชร์ไฟล์จากแอพอื่น แล้วเลือก {{ตรวจหาภัยคุกคาม}}</li><li>ถ้าผลบอกว่าอันตราย อย่าเปิดไฟล์นั้น และลบทิ้ง</li></ol>
<h2>สิ่งที่ไม่ตรวจ</h2><p>รูปภาพ เพลง และวิดีโอจะถูกข้ามเพื่อความเร็ว และ Android ไม่ให้แอพใดเปิดดูโฟลเดอร์ข้อมูลของแอพอื่น</p></div>
<h2>ฝึกสายตาก่อนพึ่งแอพ</h2><div data-demo="spot"></div>` },
      en: { t: "Scan", s: "Check at any time. A scan shows its results first and removes nothing by itself.", b: `
<div data-p="windows mac linux"><h2>Choose a scan</h2>
<figure class="pic" data-shot="scan" data-alt="The scan page"></figure>
<div class="wide"><table><tr><th>Scan</th><th class="l">What it checks</th></tr><tr><td><b>Quick scan</b></td><td class="l">Downloads, the desktop, temporary files, running programs and those that start with the system. Good for a regular check.</td></tr><tr><td><b>Full scan</b></td><td class="l">Every file that could do harm, on all drives. It takes longer, so run it while you are away.</td></tr><tr><td><b>Choose a file or folder</b></td><td class="l">Only what you pick. Good for a file you just received.</td></tr><tr><td><b>A drive</b></td><td class="l">One whole drive from the list {{Drives and devices}}, which also shows its free space and its last scan.</td></tr></table></div>
<h2>Shortcuts</h2>
<ul><li>Drag files or folders onto the window.</li><li data-p="windows">Right-click a file or folder and choose {{Scan with IngUn Antivirus}}. On Windows 11 it is under <b>Show more options</b>.</li><li data-p="windows">Right-click a drive, or an empty part of the desktop for a quick scan, and choose {{Scan now with IngUn Antivirus}}.</li><li data-p="linux">Right-click a file or folder in Dolphin or Nemo and choose to scan it with IngUn Antivirus. GNOME Files needs <code>python3-nautilus</code> for this.</li><li data-p="linux">Right-click the app’s icon in the menu of your desktop and choose {{Scan now}} or {{Scan a drive}}.</li><li data-p="windows mac">Click the IngUn icon <span data-p="windows">next to the clock</span><span data-p="mac">in the menu bar</span> and choose {{Quick scan}}.</li></ul>
<h2>What a scan does not check</h2>
<ul><li>Files larger than 300 MB.</li><li>Files inside archives other than ZIP, such as RAR or 7z. Extract them first, then check.</li><li>Pictures, music and video, which are passed over for speed.</li><li>Files the system does not let it read. The result says how many were passed over.</li></ul></div>
<div data-p="android"><h2>Scan the phone</h2><p>Press {{Scan the phone}} on the overview. The app checks the installed apps first, and then the files if you let it read them. You can go on using the phone.</p><p>It compares all apps with lists of malicious and spying apps, and looks for apps from outside the store that can control the screen, which is how banking malware works.</p>
<h2>Check a card or USB drive</h2><p>Open the tab {{Files}}. Memory cards and USB drives that are plugged in are in the list. Press {{Check}} next to the one you want.</p>
<figure class="pic" data-p="android" data-shot="scan" data-alt="The files tab (sample data)"></figure>
<h2>Check one file</h2><ol class="steps"><li>On the same tab, press {{Choose}} at {{Check one file}} and pick the file you received.</li><li>Or share a file from another app and choose {{Check for threats}}.</li><li>If the result says it is dangerous, do not open it, and delete it.</li></ol>
<h2>What it does not check</h2><p>Pictures, music and video are passed over for speed. Android keeps the data folders of other apps closed to every app.</p></div>
<h2>Train your eye too</h2><div data-demo="spot"></div>` } },

    { id: "results", g: "use", mood: "wow",
      th: { t: "อ่านผลที่เจอ", s: "ดูป้ายก่อนว่าอันตรายหรือน่าสงสัย แล้วค่อยเลือกปุ่ม", b: `
<figure class="pic" data-p="windows mac linux" data-shot="found" data-alt="ผลสแกนที่เจอสองรายการ (ข้อมูลตัวอย่าง)"></figure>
<figure class="pic" data-p="android" data-shot="found" data-alt="หน้าภาพรวมเมื่อเจอไฟล์สองรายการ กดดูรายการเพื่อจัดการ (ข้อมูลตัวอย่าง)"></figure>
<h2>อันตราย กับ น่าสงสัย</h2>
<div class="wide"><table><tr><th>ป้าย</th><th class="l">หมายความว่า</th><th class="l">ควรทำ</th></tr><tr><td><span class="tag bad">อันตราย</span></td><td class="l">ตรงกับไฟล์อันตรายที่ยืนยันแล้ว หรือมีรูปแบบที่ไฟล์ปกติไม่มี</td><td class="l"><span data-p="windows mac linux">ย้ายไปกักกันหรือลบ</span><span data-p="android">ไฟล์ให้กักกันหรือลบ แอพให้ถอนการติดตั้ง</span></td></tr><tr><td><span class="tag ask">น่าสงสัย</span></td><td class="l">มีบางอย่างที่มัลแวร์ชอบใช้ แต่ไฟล์ดีก็อาจมี เช่น สคริปต์ของผู้ดูแลระบบ หรือมีแหล่งข้อมูลเดียวที่บอกว่าอันตราย<span data-p="windows mac linux"> ชื่อจะขึ้นต้นด้วย <code>Unconfirmed</code></span> ซึ่งอาจผิดพลาดได้</td><td class="l">นึกก่อนว่าไฟล์นี้มาจากไหน ถ้าไม่รู้<span data-p="windows mac linux">ให้กักกันไว้ก่อน</span><span data-p="android">ให้กักกันไฟล์ หรือถอนแอพออก</span></td></tr></table></div>
<h2>ปุ่มในแต่ละรายการ</h2>
<ul data-p="windows mac linux"><li>{{ย้ายไปกักกัน}} ย้ายไฟล์ไปเก็บในที่ที่เปิดไม่ได้ เอากลับมาได้ภายหลัง</li><li>{{ลบไฟล์}} ลบทันทีโดยไม่เก็บสำเนา ต้องกดซ้ำที่ {{แน่ใจ?}} และเอาคืนไม่ได้</li><li>{{ไฟล์นี้ปลอดภัย}} บอกแอพว่าไฟล์นี้ไม่เป็นไร ครั้งต่อไปจะไม่เตือนไฟล์เดิมอีก</li><li>{{เปิดโฟลเดอร์}} ดูว่าไฟล์อยู่ที่ไหนก่อนตัดสินใจ</li><li>{{กักกันที่อันตรายทั้งหมด}} จัดการรายการสีแดงทีเดียว ส่วน {{ลบที่อันตรายทั้งหมด}} ลบถาวร จึงควรดูให้ครบก่อน</li><li>{{อนุญาต}} จะขึ้นเมื่อไฟล์อยู่ในโฟลเดอร์ของผู้ดูแลระบบ อนุญาตครั้งเดียว แล้วแอพจัดการไฟล์แบบนี้ได้ทุกครั้ง</li></ul>
<p data-p="windows mac linux">ก่อนรายงานไฟล์ใด แอพจะตรวจ<span data-p="windows">ลายเซ็นของ Microsoft</span><span data-p="mac">ลายเซ็นของ Apple</span><span data-p="linux">กับข้อมูลแพ็กเกจของระบบ</span> ไฟล์แท้ของระบบจึงไม่ถูกรายงาน ถ้าพบสิ่งผิดปกติในไฟล์อื่นที่ระบบต้องใช้ แอพจะบอกคุณแต่ไม่มีปุ่มกักกันหรือลบ เพราะเครื่องอาจเปิดไม่ขึ้น</p>
<p data-p="windows mac linux">ถ้ายังไม่ได้เลือก รายการจะรออยู่ใน {{รอคุณจัดการ}} ที่หน้าภาพรวมและหน้าประวัติ</p>
<p data-p="android"><b>ถ้าเป็นไฟล์</b></p><ul data-p="android"><li>{{กักกัน}} ย้ายไฟล์ไปเก็บในที่ที่เปิดไม่ได้ เอากลับมาได้ภายหลัง</li><li>{{ลบไฟล์}} ลบถาวรหลังจากถามยืนยัน เอาคืนไม่ได้</li><li>{{ไฟล์นี้ปลอดภัย}} ไม่เตือนไฟล์เดิมอีก</li></ul>
<p data-p="android"><b>ถ้าเป็นแอพ</b></p><ul data-p="android"><li>{{ถอนการติดตั้ง}} Android จะถามยืนยันอีกครั้งก่อนลบ</li><li>{{ข้อมูลแอป}} เปิดหน้าของ Android เพื่อดูสิทธิ์ที่แอพนั้นใช้</li><li>{{แอปนี้ปลอดภัย}} ไม่เตือนแอพรุ่นนี้อีก ถ้าแอพนั้นอัปเดต จะตรวจใหม่</li></ul>
<h2>ชื่อภัยอ่านอย่างไร</h2>
<p>ชื่อใต้ไฟล์บอกชนิดก่อนจุด เช่น <code>Malware.AgentTesla</code> คือมัลแวร์ตระกูล AgentTesla ส่วน <code>Script.EncodedCommand</code> คือสคริปต์ที่ซ่อนคำสั่งไว้ ดูความหมายทุกชื่อได้ใน<a href="/library#names">พจนานุกรมชื่อภัย</a></p>
<div class="warn"><div><b>ถ้าเคยเปิดไฟล์อันตรายไปแล้ว</b>ให้ตัดเน็ต กักกันไฟล์ สแกนทั้งเครื่อง แล้วเปลี่ยนรหัสผ่านสำคัญจากอุปกรณ์อื่น วิธีรับมือแต่ละชนิดอยู่ใน<a href="/library">คลังความรู้</a></div></div>` },
      en: { t: "Read the results", s: "Look at the label first: threat or suspicious. Then choose a button.", b: `
<figure class="pic" data-p="windows mac linux" data-shot="found" data-alt="A scan that found two things (sample data)"></figure>
<figure class="pic" data-p="android" data-shot="found" data-alt="The overview after two files were found. Press Take a look to deal with them (sample data)"></figure>
<h2>Threat or suspicious</h2>
<div class="wide"><table><tr><th>Label</th><th class="l">What it means</th><th class="l">What to do</th></tr><tr><td><span class="tag bad">Threat</span></td><td class="l">It matches a file that is confirmed as malicious, or has a pattern that harmless files do not have.</td><td class="l"><span data-p="windows mac linux">Quarantine or delete it</span><span data-p="android">Quarantine or delete a file, uninstall an app</span></td></tr><tr><td><span class="tag ask">Suspicious</span></td><td class="l">It does something malware likes to do, but a good file may do it too, such as an administrator’s script. Or only one source calls it malicious, which can be a mistake.<span data-p="windows mac linux"> The name then begins with <code>Unconfirmed</code>.</span></td><td class="l">Think about where it came from. If you do not know, <span data-p="windows mac linux">quarantine it</span><span data-p="android">quarantine the file or remove the app</span>.</td></tr></table></div>
<h2>The buttons</h2>
<ul data-p="windows mac linux"><li>{{Quarantine}} moves the file to a place where it cannot run. You can take it back later.</li><li>{{Delete}} removes it at once without keeping a copy. It asks {{Sure?}} and cannot be undone.</li><li>{{This file is fine}} tells the app to stop warning about this same file.</li><li>{{Show in folder}} shows where it is, before you decide.</li><li>{{Quarantine all threats}} handles all the red ones at once. {{Delete all threats}} deletes them for good, so go through the list first.</li><li>{{Allow}} appears when a file is in a folder of the administrator. Allow it once, and the app can deal with such files from then on.</li></ul>
<p data-p="windows mac linux">Before it reports a file, the app checks <span data-p="windows">the signature of Microsoft</span><span data-p="mac">the signature of Apple</span><span data-p="linux">what the package of your system says about it</span>. Genuine files of the system are not reported. If it finds something in another file that the system needs, it tells you without a button to quarantine or delete, because the computer might not start again.</p>
<p data-p="windows mac linux">What you leave undecided stays under {{Waiting for you}} on the overview and in the history.</p>
<p data-p="android"><b>For a file</b></p><ul data-p="android"><li>{{Quarantine}} moves it to a place where it cannot run. You can take it back later.</li><li>{{Delete}} removes it for good after asking you, and cannot be undone.</li><li>{{It is fine}} stops the warning about this same file.</li></ul>
<p data-p="android"><b>For an app</b></p><ul data-p="android"><li>{{Uninstall}}: Android asks you to confirm.</li><li>{{App info}} opens the Android page with that app’s permissions.</li><li>{{It is fine}} stops the warning for this version. An updated app is checked again.</li></ul>
<h2>How to read a name</h2>
<p>The part before the dot is the kind. <code>Malware.AgentTesla</code> is malware of the AgentTesla family, and <code>Script.EncodedCommand</code> is a script that hides a command. The <a href="/library#names">dictionary of names</a> explains them all.</p>
<div class="warn"><div><b>Already opened it?</b>Disconnect from the network, quarantine the file, run a full scan, and change important passwords from another device. The <a href="/library">knowledge base</a> has steps for each kind of threat.</div></div>` } },

    { id: "guard", g: "use", mood: "open",
      th: { t: "การเฝ้าระวัง", s: "ส่วนที่ทำงานเงียบ ๆ อยู่เบื้องหลัง", b: `
<div data-p="windows mac linux"><h2>เฝ้าตรงไหน</h2><p>แอพรอฟังจากระบบว่ามีไฟล์ใหม่ในดาวน์โหลด เดสก์ท็อป และรายการที่เปิดพร้อมเครื่อง เมื่อไฟล์ถูกเขียนเสร็จ แอพจะตรวจทันที ตอนไม่มีไฟล์ใหม่มันแทบไม่ทำอะไรเลย</p>
<h2>เมื่อเสียบไดรฟ์</h2><p>เมื่อเสียบ Thumbdrive, External Drive หรือใส่แผ่นดิสก์ แอพจะตรวจทั้งไดรฟ์ให้ในเบื้องหลัง คุณใช้งานต่อได้ และแอพจะบอกผลเมื่อเสร็จ อยากให้ถามก่อนหรือไม่ต้องตรวจ เลือกได้ในหน้า {{ตั้งค่า}}</p>
<h2>สแกนตามเวลา</h2><p>แอพสแกนด่วนให้เองทุกสัปดาห์ เปลี่ยนเป็นทุกวันหรือสแกนทั้งเครื่องได้ และจะแจ้งเฉพาะเมื่อพบอะไร</p>
<h2>เมื่อเจอภัย</h2><ul><li>ไฟล์ที่ยืนยันแล้วว่าเป็นมัลแวร์ จะถูกย้ายไปกักกันเอง ถ้าเปิด {{กักกันอัตโนมัติ}} ไว้ แล้วมีหน้าต่างเล็กบอกว่า {{หยุดภัยคุกคามแล้ว}}</li><li>ไฟล์อื่นที่เข้าข่าย <span class="tag bad">อันตราย</span> หรือ <span class="tag ask">น่าสงสัย</span> จะรอให้คุณตัดสินใจ</li><li>ไฟล์แท้ของระบบ แอพไม่ย้ายและไม่ลบ</li></ul>
<div data-p="windows mac"><h2>เมนูของไอคอนเล็ก</h2><p>ไอคอน IngUn อยู่<span data-p="windows">ข้างนาฬิกา ถ้าไม่เห็นให้กดลูกศรเล็กข้าง ๆ</span><span data-p="mac">บนแถบเมนูด้านบน</span></p><ul><li>{{เปิด IngUn Antivirus}}</li><li>{{สแกนด่วน}}</li><li>{{หยุดป้องกันจนกว่าจะเปิดเครื่องใหม่}} ใช้เมื่อจำเป็นจริง ๆ เท่านั้น</li></ul></div><p data-p="linux">บน Linux ไม่มีไอคอนเล็กบนแถบของเครื่อง เพราะเดสก์ท็อปบางแบบไม่มีที่ให้ แต่การเฝ้าระวังยังทำงานอยู่ ดูสถานะได้ที่มุมล่างซ้ายของแอพ</p>
<div class="warn"><div><b>ข้อจำกัดที่ควรรู้</b>การเฝ้าระวังตรวจหลังไฟล์ถูกบันทึก ไม่ได้ขวางก่อนไฟล์ถูกเปิด และไม่ได้เฝ้าทุกโฟลเดอร์ เพิ่มโฟลเดอร์ที่ใช้บ่อยได้ในหน้า {{ตั้งค่า}} ส่วนไดรฟ์ภายนอกตรวจตอนที่เสียบ ไฟล์ที่คัดลอกลงไปทีหลังต้องสั่งสแกนเอง</div></div></div>
<div data-p="android"><h2>ตรวจเป็นรอบ</h2><p>ประมาณทุก 6 ชั่วโมง เมื่อมีเน็ตและแบตเตอรี่ไม่ต่ำ แอพจะอัปเดตฐานข้อมูล ตรวจแอพที่ติดตั้งใหม่ แล้วแจ้งเตือนถ้าเจอแอพที่อาจเป็นอันตราย Android เป็นคนเลือกเวลาจริง จึงอาจช้ากว่านั้น</p>
<h2>ไฟล์ใหม่และไดรฟ์</h2><p>ถ้าอนุญาตให้อ่านไฟล์ไว้ แอพจะทำสิ่งเหล่านี้เองด้วย</p><ul><li>ตรวจไฟล์ใหม่ในโฟลเดอร์ดาวน์โหลด</li><li>ตรวจแฟลชไดรฟ์หรือการ์ดความจำเมื่อเสียบ</li><li>ตรวจไฟล์ในเครื่องทุกสัปดาห์</li><li>ย้ายไฟล์ <span class="tag bad">อันตราย</span> ที่เจอไปกักกันทันที ถ้าเปิด {{กักกันเองทันที}} ไว้ ส่วนไฟล์ที่มีแหล่งข้อมูลเดียวบอกว่าอันตรายจะรอให้คุณตัดสินใจ</li></ul><p>ทั้งหมดนี้ปรับได้ใน {{เพิ่มเติม}} แล้ว {{ตั้งค่า}}</p>
<h2>สิ่งที่แอพทำไม่ได้บน Android</h2><p>Android ไม่ให้แอพทั่วไปลบหรือกักกันแอพที่ติดตั้งแล้ว คุณจึงต้องกดถอนการติดตั้งเอง และ Android อาจหยุดการตรวจไดรฟ์ใหญ่กลางทาง แอพจะแจ้งว่าตรวจยังไม่ครบ ให้แตะเพื่อตรวจต่อ</p></div>` },
      en: { t: "Protection", s: "The part that works quietly in the background.", b: `
<div data-p="windows mac linux"><h2>What it watches</h2><p>The app waits for the system to report new files in Downloads, on the desktop and among the items that start with the computer. It checks each file as soon as it is written. While nothing new arrives it does almost nothing.</p>
<h2>When you plug in a drive</h2><p>When a thumb drive, external drive or disc arrives, the app checks all of it in the background. You can go on working, and it tells you when it is done. In {{Settings}} you can have it ask first or do nothing.</p>
<h2>Regular scans</h2><p>A quick scan runs by itself every week. You can change it to every day or to a full scan. It only tells you when it finds something.</p>
<h2>When it finds something</h2><ul><li>Confirmed malware goes to quarantine by itself if {{Quarantine automatically}} is on, and a small window says {{Threat stopped}}.</li><li>Any other <span class="tag bad">threat</span> and every <span class="tag ask">suspicious</span> file waits for your decision.</li><li>Genuine files of the system are never moved or deleted.</li></ul>
<div data-p="windows mac"><h2>The menu of the small icon</h2><p>The IngUn icon is <span data-p="windows">next to the clock. If you do not see it, press the small arrow there.</span><span data-p="mac">in the menu bar.</span></p><ul><li>{{Open IngUn Antivirus}}</li><li>{{Quick scan}}</li><li>{{Stop protecting until the next start}}: only when you really need to.</li></ul></div><p data-p="linux">On Linux there is no small icon in the panel, because not every desktop has a place for one. Protection still runs: the bottom left corner of the app shows it.</p>
<div class="warn"><div><b>Know its limits</b>It checks a file after it is saved and does not block it from being opened first. It does not watch every folder either; add those you use a lot in {{Settings}}. External drives are checked when you plug them in, so scan again if you copy files to them later.</div></div></div>
<div data-p="android"><h2>Regular checks</h2><p>About every 6 hours, when there is a connection and the battery is not low, the app updates its definitions, checks newly installed apps and notifies you if one may be dangerous. Android decides the exact time, so it can be later.</p>
<h2>New files and drives</h2><p>If you let it read files, the app also does these by itself:</p><ul><li>checks new files in the downloads folder</li><li>checks a USB drive or memory card when it is plugged in</li><li>checks the files of the phone every week</li><li>moves a <span class="tag bad">threat</span> to quarantine at once, if {{Quarantine by itself}} is on. What only one source calls malicious waits for your decision</li></ul><p>You can change all of it under {{More}}, then {{Settings}}.</p>
<h2>What it cannot do on Android</h2><p>Android does not let ordinary apps remove or quarantine installed ones, so you press uninstall yourself. Android may also end the check of a large drive early. The app then says so, and you tap to scan all of it.</p></div>` } },

    { id: "quarantine", g: "use", mood: "sleep",
      th: { t: "กักกันและเอาไฟล์คืน", s: "ที่พักของไฟล์อันตราย เปิดไม่ได้ แต่ยังเอาคืนได้ถ้าเข้าใจผิด", b: `
<h2>ลองจัดการหนึ่งไฟล์</h2><div data-demo="box"></div>
<div data-p="windows mac linux"><h2>เกิดอะไรขึ้นเมื่อกักกัน</h2><ol class="steps"><li>ถ้าโปรแกรมจากไฟล์นั้นกำลังทำงาน แอพจะปิดมันก่อน</li><li>เนื้อไฟล์ถูกแปลงจนระบบเปิดไม่ได้ แล้วย้ายไปเก็บในโฟลเดอร์ของแอพ</li><li>ไฟล์เดิมถูกลบออกจากที่เดิม</li></ol>
<figure class="pic" data-shot="quarantine" data-alt="หน้ากักกัน (ข้อมูลตัวอย่าง)"></figure>
<h2>เอาคืนหรือลบทิ้ง</h2><ul><li>{{นำกลับ}} คืนไฟล์ไปที่เดิม และแอพจะจำว่าไฟล์นี้ปลอดภัย ต้องกดซ้ำที่ {{แน่ใจ?}} ใช้เฉพาะเมื่อมั่นใจจริง ๆ</li><li>{{ลบถาวร}} ต้องกดซ้ำที่ {{แน่ใจ?}} และเอาคืนไม่ได้แล้ว</li></ul><p>ไม่ต้องรีบลบ ไฟล์ที่อยู่ในกักกันทำงานไม่ได้อยู่แล้ว</p>
<p>เมื่อได้ฐานข้อมูลใหม่ แอพจะตรวจไฟล์ในกักกันซ้ำให้ ถ้าขึ้นว่า {{ตรวจซ้ำแล้วปลอดภัย}} แปลว่าฐานข้อมูลใหม่ไม่ถือว่าไฟล์นั้นอันตรายแล้ว กด {{นำกลับ}} ได้</p>
<h2>ดูย้อนหลังในประวัติ</h2><p>หน้า {{ประวัติ}} บอกว่าตรวจอะไรเมื่อไร พบอะไร และแต่ละไฟล์ถูกจัดการอย่างไร รายการที่ขึ้นว่า {{ยังไม่ได้จัดการ}} ยังรอคุณอยู่ แอพเก็บ 1,000 เรื่องล่าสุดไว้ในเครื่องเท่านั้น และล้างได้ทุกเมื่อ</p>
<figure class="pic" data-shot="history" data-alt="หน้าประวัติ (ข้อมูลตัวอย่าง)"></figure></div>
<div data-p="android"><h2>ไฟล์ที่กักกันไว้</h2><p>เปิด {{เพิ่มเติม}} แล้ว {{ที่กักกัน}} ไฟล์ในนี้ถูกแปลงจนเปิดไม่ได้ และอยู่ในพื้นที่ที่แอพอื่นเข้าไม่ถึง</p>
<figure class="pic" data-p="android" data-shot="quarantine" data-alt="หน้าที่กักกัน (ข้อมูลตัวอย่าง)"></figure>
<ul><li>{{คืนไฟล์}} คืนไปที่เดิม และแอพจะจำว่าไฟล์นี้ปลอดภัย ใช้เฉพาะเมื่อมั่นใจจริง ๆ</li><li>{{ลบถาวร}} เอาคืนไม่ได้แล้ว</li></ul><div class="warn"><div><b>ก่อนถอน IngUn Antivirus</b>ไฟล์ในที่กักกันจะหายไปพร้อมแอพ ถ้าอยากได้ไฟล์ไหนคืนให้กดคืนก่อน</div></div>
<h2>ดูย้อนหลังในประวัติ</h2><p>{{เพิ่มเติม}} แล้ว {{ประวัติ}} บอกว่าตรวจอะไรเมื่อไร และพบอะไร</p>
<figure class="pic" data-p="android" data-shot="history" data-alt="หน้าประวัติ (ข้อมูลตัวอย่าง)"></figure>
<h2>แอพอันตรายต้องถอนการติดตั้ง</h2><p>Android ไม่ให้แอพหนึ่งย้ายหรือล็อกอีกแอพหนึ่งที่ติดตั้งแล้ว ให้กด {{ถอนการติดตั้ง}} ในรายการที่เจอ</p>
<h2>ถ้าถอนไม่ออก</h2><ol class="steps"><li>เปิดการตั้งค่าของเครื่อง ไปที่การช่วยเหลือพิเศษ แล้วปิดสิทธิ์ของแอพนั้น</li><li>ค้นหาคำว่า <b>ผู้ดูแลอุปกรณ์</b> ในการตั้งค่า แล้วปิดแอพนั้นออก</li><li>กลับมากดถอนการติดตั้งอีกครั้ง ถ้ายังไม่ได้ ให้เปิดเครื่องในเซฟโหมดแล้วลองใหม่</li></ol>
<div class="warn"><div><b>ถ้าเป็นแอพดูดเงิน</b>เปิดโหมดเครื่องบินทันที โทรหาธนาคารจากเครื่องอื่น แล้วค่อยถอนแอพ</div></div></div>` },
      en: { t: "Quarantine and restore", s: "Where dangerous files wait. They cannot run, and you can take one back if it was a mistake.", b: `
<h2>Handle one file</h2><div data-demo="box"></div>
<div data-p="windows mac linux"><h2>What quarantine does</h2><ol class="steps"><li>If a program runs from that file, the app ends it first.</li><li>The contents are changed so that no system can start them, and stored in the app’s folder.</li><li>The original file is removed.</li></ol>
<figure class="pic" data-shot="quarantine" data-alt="The quarantine page (sample data)"></figure>
<h2>Take back or delete</h2><ul><li>{{Restore}} puts the file back where it was, and the app remembers it as fine. It asks {{Sure?}}. Use it only when you are.</li><li>{{Delete}} asks {{Sure?}} and cannot be undone.</li></ul><p>There is no rush to delete: files in quarantine cannot run.</p>
<p>With new definitions, the app looks at the quarantine again. {{Fine after all}} means that they no longer call the file dangerous, so you can press {{Restore}}.</p>
<h2>Look back in the history</h2><p>{{History}} says what was checked and when, what was found, and what became of each file. Those marked {{Not dealt with}} still wait for you. The app keeps the latest 1,000 events, on this computer only, and you can clear them at any time.</p>
<figure class="pic" data-shot="history" data-alt="The history page (sample data)"></figure></div>
<div data-p="android"><h2>Files in quarantine</h2><p>Open {{More}}, then {{Quarantine}}. The files there are changed so that they cannot be opened, in a place no other app can reach.</p>
<figure class="pic" data-p="android" data-shot="quarantine" data-alt="The quarantine page (sample data)"></figure>
<ul><li>{{Restore}} puts the file back where it was, and the app remembers it as fine. Use it only when you are sure.</li><li>{{Delete}} cannot be undone.</li></ul><div class="warn"><div><b>Before you remove IngUn Antivirus</b>Files in quarantine go with the app. Restore those you want to keep first.</div></div>
<h2>Look back in the history</h2><p>{{More}}, then {{History}}, says what was checked and when, and what was found.</p>
<figure class="pic" data-p="android" data-shot="history" data-alt="The history page (sample data)"></figure>
<h2>Dangerous apps have to be uninstalled</h2><p>Android does not let one app move or lock another that is installed. Press {{Uninstall}} on what was found.</p>
<h2>If it will not uninstall</h2><ol class="steps"><li>Open the device settings, go to Accessibility and turn that app off.</li><li>Search the settings for <b>device admin</b> and turn that app off there too.</li><li>Uninstall again. If it still refuses, start the device in safe mode and retry.</li></ol>
<div class="warn"><div><b>If it is a banking scam app</b>Turn on airplane mode at once, call your bank from another phone, and then remove the app.</div></div></div>` } },

    { id: "holes", g: "use", mood: "look",
      th: { t: "ช่องโหว่ในเครื่อง", s: "โปรแกรมเก่าคือประตูที่ลืมล็อก หน้านี้บอกว่าบานไหน", b: `
<figure class="pic" data-p="windows mac linux" data-shot="holes" data-alt="หน้าช่องโหว่บอกโปรแกรมที่ควรอัปเดต (ข้อมูลตัวอย่าง)"></figure>
<figure class="pic" data-p="android" data-shot="holes" data-alt="หน้าช่องโหว่ (ข้อมูลตัวอย่าง)"></figure>
<h2>ตรวจอะไรบ้าง</h2>
<ul><li data-p="windows mac"><b>โปรแกรมที่ใช้กันมาก</b> เช่น Chrome, Edge, Firefox, WinRAR, 7-Zip, Acrobat Reader และ TeamViewer แอพเทียบรุ่นที่ติดตั้งกับช่องโหว่ที่ถูกใช้โจมตีจริง</li><li data-p="linux"><b>Google Chrome และ Microsoft Edge</b> เทียบรุ่นกับช่องโหว่ที่ถูกใช้โจมตีจริง โปรแกรมอื่นที่มากับระบบให้อัปเดตผ่านตัวจัดการแพ็กเกจของเครื่อง เพราะแต่ละค่ายแก้ช่องโหว่โดยไม่เปลี่ยนเลขรุ่น แอพจึงดูจากเลขรุ่นไม่ได้</li><li data-p="android"><b>แอพที่มีช่องโหว่ที่ถูกโจมตี</b> เทียบรุ่นที่ติดตั้งกับรายการช่องโหว่</li>
<li data-p="windows"><b>ระบบ</b> แพตช์ ไฟร์วอลล์ Microsoft Defender, SmartScreen, UAC, SMBv1 รีโมตเดสก์ท็อป และการบล็อกไดรเวอร์ที่มีช่องโหว่</li><li data-p="mac"><b>ระบบ</b> แพตช์ ไฟร์วอลล์ Gatekeeper, SIP และการเข้ารหัสดิสก์</li><li data-p="linux"><b>ระบบ</b> ไฟร์วอลล์ AppArmor หรือ SELinux การเข้าใช้จากเครื่องอื่น (SSH) การเข้ารหัสดิสก์ และระบบยังได้รับแพตช์อยู่หรือไม่ ถ้าระบบบอกไว้</li><li data-p="android"><b>ระบบ</b> อายุของแพตช์ ล็อกหน้าจอ การแก้ไขข้อบกพร่อง USB และแอพที่ควบคุมหน้าจอได้</li></ul>
<h2>แก้อย่างไร</h2>
<ol class="steps"><li>เริ่มจากรายการที่มีเครื่องหมายเตือน</li><li data-p="windows mac linux">กด {{ไปหน้าอัปเดต}} เพื่อเปิดเว็บของผู้ผลิต <span data-p="windows mac">หรือ {{เปิดตั้งค่า}} ถ้าเป็นเรื่องของระบบ</span><span data-p="linux">ส่วนเรื่องของระบบให้แก้ในการตั้งค่าของเครื่อง</span></li><li data-p="android">กดอัปเดตแอพนั้นใน Play Store หรือเปิดหน้าตั้งค่าที่แอพพาไป</li><li data-p="windows mac linux">อัปเดตเสร็จแล้วกด {{ตรวจใหม่}}</li></ol>
<h2>ช่องโหว่ทั่วโลก</h2><p>{{ช่องโหว่ที่ถูกโจมตีทั่วโลก}} มีให้ดูในแอพ และค้นข้อมูลจากแหล่งเดียวกันได้ใน<a href="/library#holes">คลังความรู้บนเว็บนี้</a>แม้ยังไม่ได้ติดตั้งแอพ</p>` },
      en: { t: "Holes on your device", s: "An outdated program is a door left unlocked. This page tells you which one.", b: `
<figure class="pic" data-p="windows mac linux" data-shot="holes" data-alt="The page lists programs to update (sample data)"></figure>
<figure class="pic" data-p="android" data-shot="holes" data-alt="The security page (sample data)"></figure>
<h2>What it checks</h2>
<ul><li data-p="windows mac"><b>Widely used programs</b> such as Chrome, Edge, Firefox, WinRAR, 7-Zip, Acrobat Reader and TeamViewer. The installed version is compared with holes used in real attacks.</li><li data-p="linux"><b>Google Chrome and Microsoft Edge</b>, compared with holes used in real attacks. Update everything else with the package manager of your system: distributions close holes without changing the version, so its number would tell the app nothing.</li><li data-p="android"><b>Apps with exploited holes</b>: the installed versions are compared with the list.</li>
<li data-p="windows"><b>The system</b>: patches, firewall, Microsoft Defender, SmartScreen, UAC, SMBv1, remote desktop and the blocking of vulnerable drivers.</li><li data-p="mac"><b>The system</b>: patches, firewall, Gatekeeper, SIP and disk encryption.</li><li data-p="linux"><b>The system</b>: firewall, AppArmor or SELinux, access from other computers (SSH), disk encryption, and whether the system still gets patches, if it says so.</li><li data-p="android"><b>The system</b>: age of the patches, screen lock, USB debugging, and apps that can control the screen.</li></ul>
<h2>How to fix them</h2>
<ol class="steps"><li>Start with those that carry a warning sign.</li><li data-p="windows mac linux">Press {{Get the update}} for the maker’s page<span data-p="windows mac">, or {{Open settings}} for the system.</span><span data-p="linux">. What concerns the system you change in its own settings.</span></li><li data-p="android">Update the app in the Play Store, or open the settings page the app leads you to.</li><li data-p="windows mac linux">Press {{Check again}} afterwards.</li></ol>
<h2>Holes worldwide</h2><p>The app lists them under {{Exploited worldwide}}, and you can search the same source in the <a href="/library#holes">knowledge base on this site</a>, even without the app.</p>` } },

    { id: "links", g: "use", mood: "wink",
      th: { t: "ตรวจลิงก์ และใช้กับ IngUn Browser", s: "สงสัยลิงก์ในแชต ให้ตรวจก่อนเปิด", b: `
<h2>ตรวจลิงก์</h2><ol class="steps"><li>คัดลอกลิงก์โดยไม่ต้องเปิด <span data-p="windows mac linux">คลิกขวาที่ลิงก์แล้วเลือกคัดลอก</span><span data-p="android">กดลิงก์ค้างไว้แล้วเลือกคัดลอก</span></li><li>วางในช่อง {{ตรวจลิงก์หรือเว็บไซต์}} ที่หน้าภาพรวม แล้วกด {{ตรวจ}}</li><li>ถ้าแอพบอกว่า {{อยู่ในรายชื่อเว็บอันตราย อย่าเปิด}} ให้ปิดและลบข้อความนั้น</li><li>ถ้าแอพบอกว่า {{อาจแอบอ้างเป็น}} ธนาคารหรือบริการใด อย่าเปิดลิงก์นั้น ให้ใช้ที่อยู่ของเว็บจริงที่แอพบอก</li></ol>
<p>การตรวจเทียบกับรายชื่อและกฎที่เก็บไว้ในเครื่อง ลิงก์ของคุณไม่ถูกส่งออกไปไหน</p>
<div class="warn"><div><b>ไม่อยู่ในรายชื่อ ไม่ได้แปลว่าปลอดภัย</b>เว็บปลอมเกิดใหม่ทุกวัน ก่อนกรอกรหัสผ่านหรือเลขบัตร ให้อ่านชื่อเว็บในแถบที่อยู่ทีละตัวอักษร</div></div>
<h2>สแกนทุกเว็บใน IngUn Browser</h2><p>ใช้กับ <a href="https://ingun-browser.vercel.app/">IngUn Browser</a> รุ่น 0.7 ขึ้นไป<span data-p="linux"> บน Linux ใช้รุ่น 0.8 ขึ้นไป</span> เมื่อเปิด {{ทำงานร่วมกับ IngUn Browser}} ไว้ เบราว์เซอร์จะตรวจทุกเว็บที่คุณเข้า และหยุดให้เมื่อเจอสิ่งเหล่านี้</p><ul><li>เว็บที่อยู่ในรายชื่อเว็บอันตราย</li><li>เว็บที่แอบอ้างเป็นธนาคาร ขนส่ง หน่วยงานรัฐ หรือบริการดัง แม้ยังไม่มีในรายชื่อ พร้อมบอกที่อยู่ของเว็บจริง</li><li>หน้าเว็บที่หลอกให้คัดลอกคำสั่งไปรันในเครื่อง</li><li>หน้าที่ขอรหัสผ่านหรือเลขบัตรโดยไม่เข้ารหัส</li></ul><p>ไฟล์ที่ดาวน์โหลดเสร็จจะถูกส่งให้แอพตรวจด้วย ทั้งหมดนี้ทำในเครื่อง ไม่ส่งที่อยู่เว็บไปที่ใด</p>
<h2>โหมดเข้มงวด</h2><p>เปิด {{โหมดเข้มงวด}} ได้ใน<span data-p="windows mac linux">หน้า {{ตั้งค่า}}</span><span data-p="android"> {{เพิ่มเติม}} แล้ว {{ตั้งค่า}}</span> ปกติจะปิดไว้ เมื่อเปิดแล้ว</p><ul><li>กั้นเว็บที่น่าสงสัยเพียงเล็กน้อย และเว็บที่ไม่เข้ารหัส</li><li>ข้ามคำเตือนของเว็บในรายชื่ออันตรายไม่ได้</li><li data-p="windows mac linux">กักกันไฟล์น่าสงสัยที่ดาวน์โหลดผ่าน IngUn Browser ด้วย</li></ul><p>โหมดนี้อาจเตือนเว็บปกติบ่อยขึ้น เหมาะกับเครื่องของคนที่ถูกหลอกได้ง่าย เช่น เด็กหรือผู้สูงอายุ</p>` },
      en: { t: "Check links, and IngUn Browser", s: "Not sure about a link in a chat? Check it before you open it.", b: `
<h2>Check a link</h2><ol class="steps"><li>Copy the link without opening it: <span data-p="windows mac linux">right-click it and choose copy.</span><span data-p="android">hold it and choose copy.</span></li><li>Paste it under {{Check a link or website}} on the overview and press {{Check}}.</li><li>If the app says it {{is on the list of dangerous sites}}, close it and delete the message.</li><li>If it says that the site {{may only pretend to be}} a bank or service, do not open the link. Use the real address that the app names.</li></ol>
<p>The link is compared with a list and rules on your device. It is not sent anywhere.</p>
<div class="warn"><div><b>Not on the list does not mean safe</b>New fake sites appear every day. Before you type a password or card number, read the site’s name in the address bar letter by letter.</div></div>
<h2>Every site is scanned in IngUn Browser</h2><p>This needs <a href="https://ingun-browser.vercel.app/">IngUn Browser</a> 0.7 or later<span data-p="linux">, on Linux 0.8 or later</span>. With {{Work with IngUn Browser}} on, the browser checks every site you open and stops at these:</p><ul><li>sites on the list of dangerous ones</li><li>sites that pretend to be a bank, parcel service, authority or well-known service, even before a list knows them. It names the real address</li><li>pages that get you to copy a command and run it</li><li>pages that ask for a password or card number without encryption</li></ul><p>The app also checks finished downloads. All of it happens on your device, and no address is sent anywhere.</p>
<h2>Strict protection</h2><p>Turn on {{Strict protection}} <span data-p="windows mac linux">in {{Settings}}</span><span data-p="android">under {{More}}, then {{Settings}}</span>. It is off at first. When on, it</p><ul><li>also stops slightly doubtful sites and those without encryption</li><li>allows no way past the warning about sites on the dangerous list</li><li data-p="windows mac linux">also quarantines suspicious files downloaded with IngUn Browser</li></ul><p>Harmless sites are stopped more often. It suits the devices of people who are easily deceived, such as children or older relatives.</p>` } },

    { id: "news", g: "use", mood: "happy",
      th: { t: "ข่าวไอที", s: "หัวข้อข่าวความปลอดภัยทั้งไทยและต่างประเทศ", b: `
<h2>อ่านข่าว</h2><p>หน้า {{ข่าวไอที}} รวมหัวข้อจากแหล่งข่าวความปลอดภัย<span data-p="windows mac linux"> เลือกได้ระหว่าง {{ข่าวไทย}} และ {{ข่าวต่างประเทศ}}</span> กดหัวข้อที่สนใจ แล้วเว็บต้นทางจะเปิดในเบราว์เซอร์ของคุณ</p>
<h2>ข่าวมาจากไหน</h2><p>หัวข้อข่าวมากับฐานข้อมูลของแอพ แอพจึงไม่ได้ติดต่อสำนักข่าวเองจนกว่าคุณจะกดเปิดข่าว ถ้ายังไม่มีข่าว ให้กด {{อัปเดตฐานข้อมูล}} ในหน้าอัปเดต</p>` },
      en: { t: "Security news", s: "Security headlines in Thai and English.", b: `
<h2>Read the news</h2><p><span data-p="windows mac linux">{{Security news}}</span><span data-p="android">{{News}}</span> gathers headlines from security sources.<span data-p="windows mac linux"> Switch between {{Thai}} and {{English}}.</span> Press one to open it at its source, in your browser.</p>
<h2>Where the headlines come from</h2><p>They arrive with the definitions, so the app does not contact any news site until you open a story. If the page is empty, press {{Update definitions}} on the updates page.</p>` } },

    { id: "update", g: "more", mood: "wink",
      th: { t: "อัปเดต", s: "มีสองอย่างที่ต้องใหม่เสมอ คือฐานข้อมูลภัยและตัวแอพ", b: `
<figure class="pic" data-p="windows mac linux" data-shot="update" data-alt="หน้าอัปเดต (ตัวเลขเปลี่ยนไปตามฐานข้อมูลแต่ละรุ่น)"></figure>
<figure class="pic" data-p="android" data-shot="update" data-alt="หน้าอัปเดตบน Android"></figure>
<p data-p="android">หน้านี้อยู่ใน {{เพิ่มเติม}} แล้ว {{อัปเดต}}</p>
<h2>ฐานข้อมูลภัย</h2><p>แอพตรวจหาฐานข้อมูลใหม่เองทุก 6 ชั่วโมง<span data-p="windows mac linux">ขณะเฝ้าระวัง</span> อยากได้ทันทีให้กด {{อัปเดตฐานข้อมูล}} แอพรับเฉพาะฐานข้อมูลที่มีลายเซ็นดิจิทัลของโครงการ และไม่รับชุดที่เก่ากว่าที่มีอยู่</p>
<h2>ตัวแอพ</h2><p>แอพตรวจหารุ่นใหม่ทุก 6 ชั่วโมง<span data-p="windows mac linux">ขณะเฝ้าระวัง</span> และตอนที่คุณเปิดแอพ แต่ไม่เกินชั่วโมงละครั้ง ถ้าพบจะเปิดหน้าต่างบอกว่ารุ่นใหม่มีอะไรบ้าง</p>
<figure class="pic" data-p="windows mac linux" data-shot="offer" data-alt="หน้าต่างบอกว่ามีรุ่นใหม่ (ข้อมูลตัวอย่าง)"></figure>
<ol class="steps"><li>อ่าน {{มีอะไรใหม่}} แล้วกด {{อัปเดตเลย}} หรือ {{ไว้ทีหลัง}} ถ้าขึ้นว่า {{แพตช์ความปลอดภัย ควรอัปเดตทันที}} ไม่ควรรอ</li><li>ระหว่างดาวน์โหลด กด {{ดาวน์โหลดต่อเบื้องหลัง}} แล้วใช้แอพต่อได้ หรือกด {{ยกเลิก}}</li><li>เมื่อดาวน์โหลดเสร็จ แอพจะถามก่อน กด {{ติดตั้งทันที}} <span data-p="windows mac linux">แอพจะปิด อัปเดต แล้วเปิดขึ้นมาใหม่</span><span data-p="android">แล้วยืนยันถ้า Android ถาม</span><span data-p="linux"> ถ้าติดตั้งจาก .deb หรือ .rpm ระบบจะถามรหัสผ่านก่อน</span> ถ้ากด {{ไว้ทีหลัง}} แอพจะถามอีกครั้งเมื่อเปิดครั้งต่อไป</li></ol>
<p>แอพไม่ติดตั้งรุ่นใหม่เองโดยที่คุณไม่ได้กด และรับเฉพาะรุ่นที่มีลายเซ็นดิจิทัลของโครงการ <a href="/source#verify">ดูว่าลายเซ็นช่วยอะไร</a></p>` },
      en: { t: "Updates", s: "Two things have to stay fresh: the definitions and the app.", b: `
<figure class="pic" data-p="windows mac linux" data-shot="update" data-alt="The updates page (the numbers change with each set of definitions)"></figure>
<figure class="pic" data-p="android" data-shot="update" data-alt="The updates page on Android"></figure>
<p data-p="android">This page is under {{More}}, then {{Updates}}.</p>
<h2>Definitions</h2><p>The app looks for new definitions every 6 hours<span data-p="windows mac linux"> while protection is on</span>. Press {{Update definitions}} to get them now. It accepts only definitions with the project’s digital signature, and none older than those it has.</p>
<h2>The app</h2><p>The app looks for a new version every 6 hours<span data-p="windows mac linux"> while protection is on</span>, and when you open it, though at most once an hour. If there is one, a window tells you what it brings.</p>
<figure class="pic" data-p="windows mac linux" data-shot="offer" data-alt="The window about a new version (sample data)"></figure>
<ol class="steps"><li>Read {{What is new}}, then press {{Update now}} or {{Later}}. If it says {{A security patch. Update now.}}, do not wait.</li><li>During the download, press {{Continue in the background}} to go on using the app, or {{Cancel}}.</li><li>When the download is complete, the app asks first. Press {{Install now}}<span data-p="windows mac linux"> and the app closes, updates and opens again.</span><span data-p="android"> and confirm if Android asks.</span><span data-p="linux"> If you installed the .deb or .rpm, the system asks for your password first.</span> If you press {{Later}}, it asks again the next time you open it.</li></ol>
<p>The app never installs a new version without you pressing the button, and accepts only versions with the project’s digital signature. <a href="/source#verify">What the signature does</a></p>` } },

    { id: "settings", g: "more", mood: "open",
      th: { t: "ตั้งค่า", s: "ค่าเริ่มต้นเหมาะกับคนส่วนใหญ่แล้ว", b: `
<figure class="pic" data-p="windows mac linux" data-shot="settings" data-alt="หน้าตั้งค่า"></figure>
<div data-p="windows mac linux"><h2>แต่ละข้อทำอะไร</h2><ul><li>{{เฝ้าระวังไฟล์ใหม่}} เปิดไว้เพื่อให้แอพตรวจไฟล์ที่เพิ่งเข้ามา และเริ่มทำงานพร้อมเครื่อง</li><li>{{กักกันอัตโนมัติ}} ย้ายเฉพาะไฟล์ที่ยืนยันแล้วว่าเป็นมัลแวร์ ถ้าปิด แอพจะแจ้งแต่ไม่ย้ายไฟล์ให้</li><li>{{อนุญาตให้จัดการไฟล์ของระบบ}} ให้แอพกักกันและลบไฟล์อันตรายในโฟลเดอร์ของผู้ดูแลได้<span data-p="windows mac"> กด {{ยกเลิกสิทธิ์}} เมื่อไรก็ได้</span></li><li>{{เมื่อเสียบ Thumbdrive หรือ External Drive}} เลือก {{สแกนทันที}} {{ถามก่อน}} หรือ {{ไม่ทำอะไร}}</li><li>{{สแกนอัตโนมัติ}} เลือกปิด ทุกวัน หรือทุกสัปดาห์ และเลือกแบบด่วนหรือทั้งเครื่อง</li><li>{{โฟลเดอร์ที่เฝ้าเพิ่ม}} ใส่โฟลเดอร์ที่คุณเก็บไฟล์ใหม่บ่อย ๆ</li><li>{{โฟลเดอร์ที่ไม่ต้องตรวจ}} ใช้เมื่อมั่นใจเท่านั้น ไฟล์อันตรายในนั้นจะไม่ถูกพบ</li><li>{{แจ้งเฉพาะเรื่องสำคัญ}} ไม่แจ้งเมื่อเริ่มตรวจไดรฟ์หรือตรวจแล้วไม่พบอะไร</li><li>{{ทำงานร่วมกับ IngUn Browser}} สแกนทุกเว็บที่เปิดและไฟล์ที่ดาวน์โหลด ถ้าปิด เบราว์เซอร์จะไม่ถามแอพ</li><li>{{โหมดเข้มงวด}} กั้นเว็บมากกว่าปกติ <a href="#links">ดูว่าเพิ่มอะไรบ้าง</a></li><li>{{ตรวจหารุ่นใหม่อัตโนมัติ}} ถ้าปิด แอพจะไม่ถามหารุ่นใหม่เอง คุณต้องกด {{ตรวจหารุ่นใหม่}} ในหน้าอัปเดต ส่วนฐานข้อมูลภัยยังอัปเดตตามเดิม</li><li>{{ภาษา}} และ {{ธีม}} เลือกไทยหรืออังกฤษ สว่าง มืด หรือตามระบบ</li><li>{{ไฟล์ที่คุณบอกว่าปลอดภัย}} กด {{ล้างรายการ}} ถ้าเคยกดผิด แล้วสแกนใหม่</li></ul></div>
<div data-p="android"><h2>บน Android</h2><p>เปิด {{เพิ่มเติม}} แล้ว {{ตั้งค่า}}</p><figure class="pic" data-p="android" data-shot="settings" data-alt="หน้าตั้งค่าบน Android"></figure><ul><li>{{เมื่อเสียบไดรฟ์หรือการ์ด}} เลือก {{ตรวจทันที}} {{ถามก่อน}} หรือ {{ไม่ทำอะไร}}</li><li>{{ตรวจไฟล์ในเครื่องตามเวลา}} ทุกวัน ทุกสัปดาห์ หรือปิด</li><li>{{ตรวจไฟล์ที่ดาวน์โหลดใหม่}} ตรวจเมื่อมีไฟล์ใหม่ในโฟลเดอร์ดาวน์โหลด</li><li>{{กักกันเองทันที}} ถ้าปิด แอพจะแจ้งแต่ไม่ย้ายไฟล์ให้</li><li>{{ทำงานร่วมกับ IngUn Browser}} สแกนทุกเว็บที่เปิดและไฟล์ที่ดาวน์โหลด ถ้าปิด เบราว์เซอร์จะไม่ถามแอพ</li><li>{{โหมดเข้มงวด}} กั้นเว็บมากกว่าปกติ <a href="#links">ดูว่าเพิ่มอะไรบ้าง</a></li><li>{{หน้าตาแอป}} สว่าง มืด หรือตามเครื่อง ส่วนภาษาใช้ตามเครื่อง</li><li>{{แจ้งเฉพาะเมื่อพบภัย}} ไม่แจ้งเมื่อตรวจไดรฟ์แล้วปลอดภัย</li><li>{{รายการที่ถือว่าปลอดภัย}} กด {{เอาออก}} ถ้าเคยกดผิด</li></ul></div>` },
      en: { t: "Settings", s: "The defaults suit most people.", b: `
<figure class="pic" data-p="windows mac linux" data-shot="settings" data-alt="The settings page"></figure>
<div data-p="windows mac linux"><h2>What each one does</h2><ul><li>{{Watch for new files}}: keeps checking what arrives, and starts with the computer.</li><li>{{Quarantine automatically}}: moves only confirmed malware. When off, the app tells you but does not move the file.</li><li>{{Allow it to deal with files of the system}}: lets the app quarantine and delete threats in folders of the administrator.<span data-p="windows mac"> Press {{Take back}} at any time.</span></li><li>{{When a thumb drive or external drive is plugged in}}: {{Scan at once}}, {{Ask first}} or {{Do nothing}}.</li><li>{{Scan by itself}}: off, every day or every week, as a quick or full scan.</li><li>{{More folders to watch}}: add those where you often keep new files.</li><li>{{Folders to leave out}}: only when you are sure. Dangerous files in them are not found.</li><li>{{Only important messages}}: nothing is shown when the check of a drive begins or finds nothing.</li><li>{{Work with IngUn Browser}}: scans every site you open and what you download. When off, the browser does not ask the app.</li><li>{{Strict protection}}: stops more sites than usual. <a href="#links">What it adds</a></li><li>{{Look for new versions automatically}}: when off, the app does not ask by itself, so press {{Check for updates}} on the updates page. Definitions are still updated.</li><li>{{Language}} and {{Theme}}: Thai or English; light, dark or as the system.</li><li>{{Files you said are fine}}: press {{Clear the list}} if you marked one by mistake, then scan again.</li></ul></div>
<div data-p="android"><h2>On Android</h2><p>Open {{More}}, then {{Settings}}.</p><figure class="pic" data-p="android" data-shot="settings" data-alt="The settings on Android"></figure><ul><li>{{When a drive or card is plugged in}}: {{Check it at once}}, {{Ask first}} or {{Do nothing}}.</li><li>{{Check the phone regularly}}: every day, every week or off.</li><li>{{Check new downloads}}: when a new file is in the downloads folder.</li><li>{{Quarantine by itself}}: when off, the app tells you but does not move the file.</li><li>{{Work with IngUn Browser}}: scans every site you open and what you download. When off, the browser does not ask the app.</li><li>{{Strict protection}}: stops more sites than usual. <a href="#links">What it adds</a></li><li>{{Appearance}}: light, dark or the same as the phone. The language is always that of the phone.</li><li>{{Only tell me about threats}}: stays silent when a drive is fine.</li><li>{{Things you said are fine}}: press {{Remove}} if you marked one by mistake.</li></ul></div>` } },

    { id: "help", g: "more", mood: "look",
      th: { t: "ปัญหาที่พบบ่อย", s: "คำตอบสั้น ๆ สำหรับเรื่องที่คนถามกันมาก", b: `
<h2>การใช้งาน</h2>
<details><summary>ใช้คู่กับโปรแกรมป้องกันตัวอื่นได้ไหม</summary><div><p>ได้ และเราแนะนำให้เปิดการป้องกันที่มากับระบบไว้เสมอ แอพนี้ไม่ได้ฝังตัวลึกในระบบ จึงไม่ปิดโปรแกรมป้องกันตัวอื่น</p></div></details>
<details><summary>แอพบอกว่าไฟล์ของฉันอันตราย แต่ฉันมั่นใจว่าไม่ใช่</summary><div><p data-p="windows mac linux">กด {{ไฟล์นี้ปลอดภัย}} หรือ {{นำกลับ}} จากหน้ากักกัน</p><p data-p="android">กด {{แอปนี้ปลอดภัย}} หรือ {{ไฟล์นี้ปลอดภัย}} ถ้ากักกันไปแล้วให้กด {{คืนไฟล์}} ในที่กักกัน</p><p>แล้วแจ้งชื่อที่แอพแสดงมาที่ <a href="https://github.com/erkawit/ingun-antivirus/issues">หน้าแจ้งปัญหาบน GitHub</a> เพื่อให้เราแก้กฎ อย่าแนบไฟล์ที่มีข้อมูลส่วนตัว เพราะหน้านั้นเป็นสาธารณะ</p></div></details>
<details data-p="windows mac linux"><summary>กักกันหรือลบไฟล์ไม่ได้</summary><div><p>ถ้าแอพบอกว่าไฟล์อยู่ในโฟลเดอร์ของผู้ดูแลระบบ ให้กด {{อนุญาต}} หนึ่งครั้ง แล้วแอพจะทำต่อให้เอง ถ้าบอกว่าอุปกรณ์อ่านได้อย่างเดียว เช่น แผ่นดิสก์ จะลบไฟล์จากตรงนั้นไม่ได้ ให้เลิกใช้แผ่นนั้น ถ้ายังไม่สำเร็จ ไฟล์อาจเป็นของระบบหรือมีโปรแกรมใช้อยู่ ให้เปิดเครื่องใหม่แล้วลองอีกครั้ง</p></div></details>
<details><summary>อัปเดตไม่ได้ หรือขึ้นว่าติดต่อเซิร์ฟเวอร์ไม่ได้</summary><div><p>แอพดาวน์โหลดจาก GitHub ให้ลองเปิด github.com ในเบราว์เซอร์ ถ้าเปิดไม่ได้ เน็ตที่ใช้อยู่อาจกั้นไว้ ถ้าเปิดได้ให้รอสักพักแล้วลองใหม่</p></div></details>
<details data-p="windows"><summary>หน้าต่างไม่ขึ้น</summary><div><p>แอพใช้ WebView2 ของ Microsoft ในการแสดงหน้าต่าง ถ้าเครื่องไม่มี แอพจะเปิดหน้าดาวน์โหลดของ Microsoft ให้ ติดตั้งแล้วเปิดแอพใหม่</p></div></details>
<details data-p="linux"><summary>ติดตั้งแล้วเปิดไม่ขึ้นบน Linux</summary><div><p>แอพใช้ GTK 3 และ WebKitGTK 4.1 ของเครื่อง ตัวติดตั้งแบบ .deb และ .rpm เรียกมาให้เอง ถ้าใช้ .tar.gz ให้ติดตั้งเองก่อน บน Arch ใช้ <code>sudo pacman -S gtk3 webkit2gtk-4.1</code></p></div></details>
<h2>ความเป็นส่วนตัว</h2>
<details><summary>แอพส่งไฟล์หรือประวัติของฉันไปที่ไหนไหม</summary><div><p>ในโค้ดรุ่นที่เราใช้เขียนคู่มือนี้ไม่มีส่วนที่อัปโหลดไฟล์ รายชื่อไฟล์ หรือลิงก์ที่ตรวจ แอพติดต่อเฉพาะ GitHub เพื่อดาวน์โหลดฐานข้อมูลและรุ่นใหม่ อ่านรายละเอียดและตรวจเองได้ที่<a href="/source">หน้าตรวจสอบซอร์สโค้ด</a></p></div></details>
<h2>ทดสอบว่าแอพทำงาน</h2>
<p>วงการแอนตี้ไวรัสมีไฟล์ทดสอบมาตรฐานชื่อ <a href="https://www.eicar.org/download-anti-malware-testfile/">EICAR</a> ซึ่งไม่เป็นอันตราย ดาวน์โหลดมาแล้วแอพควรบอกว่าเจอ <code>EICAR-Test-File</code> โปรแกรมป้องกันตัวอื่นในเครื่องอาจจับได้ก่อน</p>` },
      en: { t: "Common questions", s: "Short answers to what people ask most.", b: `
<h2>Using the app</h2>
<details><summary>Can I use it next to another antivirus?</summary><div><p>Yes, and we recommend that you always keep the protection of your system on. This app does not hook deep into the system, so it does not switch other protection off.</p></div></details>
<details><summary>It calls my file a threat, but I am sure it is not</summary><div><p data-p="windows mac linux">Press {{This file is fine}}, or {{Restore}} in quarantine.</p><p data-p="android">Press {{It is fine}}, or {{Restore}} if it is in quarantine already.</p><p>Then tell us the name the app showed on the <a href="https://github.com/erkawit/ingun-antivirus/issues">issues page on GitHub</a>, so we can fix the rule. That page is public, so do not attach anything private.</p></div></details>
<details data-p="windows mac linux"><summary>It could not quarantine or delete a file</summary><div><p>If the app says that the file is in a folder of the administrator, press {{Allow}} once and it goes on by itself. If it says that the device can only be read, such as a disc, nothing on it can be deleted, so stop using it. Otherwise the file may belong to the system or be in use: restart the computer and try again.</p></div></details>
<details><summary>Updates fail, or the server cannot be reached</summary><div><p>The app downloads from GitHub. Try github.com in your browser. If it does not open, your network may block it. If it does, wait a while and try again.</p></div></details>
<details data-p="windows"><summary>The window does not appear</summary><div><p>The app shows its window with Microsoft’s WebView2. If it is missing, the app opens Microsoft’s download page. Install it and start the app again.</p></div></details>
<details data-p="linux"><summary>It is installed but does not start on Linux</summary><div><p>The app uses GTK 3 and WebKitGTK 4.1 of your system. The .deb and .rpm bring them along. With the .tar.gz, install them yourself first. On Arch: <code>sudo pacman -S gtk3 webkit2gtk-4.1</code></p></div></details>
<h2>Privacy</h2>
<details><summary>Does the app send my files or history anywhere?</summary><div><p>The code this guide is based on has no part that uploads files, file names or the links you check. The app contacts only GitHub, to download definitions and new versions. See the details and check for yourself on the <a href="/source">source page</a>.</p></div></details>
<h2>Test that it works</h2>
<p>There is a harmless standard test file called <a href="https://www.eicar.org/download-anti-malware-testfile/">EICAR</a>. Download it and the app should report <code>EICAR-Test-File</code>. Another antivirus on the device may catch it first.</p>` } }
  ]
};

const SPOTS = [
  [71, 16, "สถานะเครื่อง", "State of the computer", "ประโยคเดียวบอกว่าเครื่องเป็นอย่างไรและต้องทำอะไรต่อ", "One sentence on how things are and what to do next."],
  [71, 27, "ปุ่มสแกน", "Scan buttons", "สแกนด่วนสำหรับทุกวัน สแกนทั้งเครื่องสำหรับนาน ๆ ครั้ง", "Quick scan for every day, full scan once in a while."],
  [97, 39, "การ์ดสรุป", "Summary cards", "สแกนล่าสุด อายุของฐานข้อมูล ช่องโหว่ในเครื่อง และไฟล์ในกักกัน กดเพื่อไปหน้านั้น", "Last scan, age of the definitions, holes and files in quarantine. Press one to open it."],
  [30, 61.5, "เรื่องล่าสุด", "Lately", "แอพเพิ่งทำอะไรไปบ้าง เลื่อนลงอีกจะเจอช่องตรวจลิงก์ และรายการป้องกันที่ทำงานให้เอง ถ้าหน้าต่างกว้าง สองส่วนนี้อยู่ทางขวา", "What the app did last. Further down you can check a link and see what is protected by itself. In a wide window these two are on the right."],
  [17, 33, "เมนู", "Menu", "ตัวเลขข้างเมนูบอกว่ามีเรื่องรอให้ดู", "A number next to an entry means something is waiting."],
  [14, 96, "ไฟสถานะ", "Status light", "สีเขียวแปลว่ากำลังเฝ้าระวังไฟล์ใหม่", "Green means new files are being watched."]
];

window.BOOK.widgets = {
  tour: (box, k) => k.pins(box, "home", k.L("แตะตัวเลขบนภาพ หรือแตะรายการด้านล่าง", "Tap a number on the picture, or an item below"), SPOTS),
  spot(box, { el, button, L }, say) {
    const files = [
      ["ใบแจ้งหนี้.pdf.exe", "invoice.pdf.exe", 1, "นามสกุลจริงคือ .exe ซึ่งเป็นโปรแกรม คำว่า .pdf ใส่มาหลอกตา", "The real type is .exe, a program. The .pdf is there to fool you."],
      ["ตารางเรียน.pdf", "timetable.pdf", 0, "เป็น PDF ธรรมดา ถ้าคุณกำลังรอไฟล์นี้อยู่ก็เปิดได้ แต่ถ้าคนไม่รู้จักส่งมายังควรตรวจก่อน", "An ordinary PDF. Fine if you expected it; check it first if a stranger sent it."],
      ["รูปถ่าย.jpg.lnk", "photo.jpg.lnk", 1, ".lnk คือทางลัดที่สั่งเปิดโปรแกรมได้ รูปจริงจะลงท้ายด้วย .jpg", ".lnk is a shortcut that can start a program. A real photo ends in .jpg."],
      ["คูปองเงินคืน.apk", "refund-coupon.apk", 1, ".apk คือแอพ Android หน่วยงานและธนาคารไม่ส่งแอพให้ติดตั้งทางแชต", ".apk is an Android app. Banks and agencies do not send apps in chats."]
    ];
    const list = el("div", "sort"); let right = 0, n = 0;
    files.forEach(([th, en, bad, why, whyEn]) => {
      const row = el("div"), acts = el("div", "acts");
      const pick = v => { const ok = v === bad; n++; if (ok) right++; row.className = ok ? "ok" : "no"; acts.replaceChildren(el("span", "tag " + (bad ? "bad" : "good"), bad ? L("อย่าเปิด", "Do not open") : L("เปิดได้", "Fine"))); row.append(el("p", "", L(why, whyEn))); say(n < files.length ? (ok ? L("ถูกต้อง", "Right") : L("ข้อนี้พลาดได้ง่าย ลองอ่านเหตุผลดู", "Easy to miss. See why.")) : L(`ครบแล้ว ถูก ${right} จาก ${files.length} ข้อ`, `Done: ${right} of ${files.length} right`)) };
      acts.append(button("btn", L("เปิดได้", "Fine"), () => pick(0)), button("btn", L("อย่าเปิด", "Do not open"), () => pick(1)));
      row.append(el("span", "", L(th, en)), acts); list.append(row);
    });
    box.append(list); say(L("อ่านชื่อไฟล์ให้จบถึงตัวสุดท้าย", "Read each name to its very end"));
  },
  box(box, { el, button, L, device }, say) {
    const phone = device() === "android", duo = el("div", "duo"), acts = el("div", "acts"), name = L("ใบแจ้งหนี้.pdf.exe", "invoice.pdf.exe"); let at = 0, sure = false; // 0 downloads, 1 quarantine, 2 gone
    const draw = () => {
      duo.replaceChildren(...[L("ดาวน์โหลด", "Downloads"), L("กักกัน", "Quarantine")].map((t, i) => { const b = el("div", "box"); b.append(el("b", "", t)); if (!i) { const f = el("div", "f", L("ตารางเรียน.pdf", "timetable.pdf")); f.style.setProperty("--c", "var(--mint)"); b.append(f) } if (at === i) { const f = el("div", "f", name); f.style.setProperty("--c", i ? "var(--hair)" : "#ff1228"); b.append(f) } return b }));
      acts.replaceChildren(...(at === 0 ? [button("btn go", phone ? L("กักกัน", "Quarantine") : L("ย้ายไปกักกัน", "Quarantine"), () => { at = 1; draw(); say(L("ย้ายแล้ว ไฟล์ยังอยู่แต่เปิดไม่ได้", "Moved. The file still exists but cannot run.")) })]
        : at === 1 ? [button("btn", phone ? L("คืนไฟล์", "Restore") : L("นำกลับ", "Restore"), () => { at = 0; sure = false; draw(); say(L("ไฟล์กลับที่เดิม ในแอพจริงจะจำว่าไฟล์นี้ปลอดภัยด้วย จึงควรทำเมื่อมั่นใจเท่านั้น", "It is back, and the real app now trusts it. Do this only when you are sure.")) }), button("btn", sure ? L("แน่ใจ?", "Sure?") : L("ลบถาวร", "Delete"), () => { if (!sure) { sure = true; draw(); return say(L("กดอีกครั้งเพื่อยืนยัน", "Press again to confirm")) } at = 2; draw(); say(L("ลบแล้ว เอาคืนไม่ได้", "Deleted for good")) })]
        : [button("btn", L("เริ่มใหม่", "Start over"), () => { at = 0; sure = false; draw(); say(L("ลองใหม่ได้เลย", "Try again")) })]));
    };
    box.append(duo, acts); draw(); say(L("สแกนเจอไฟล์อันตรายในดาวน์โหลด ลองกดปุ่มดู", "A scan found a threat in Downloads. Press the button."));
  }
};
}
