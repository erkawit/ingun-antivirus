// The knowledge base: what is always there. library-live.js adds what comes from the feeds.
{
const { KINDS } = window.THREATS;
// For each kind of THREATS.KINDS, in the same order: address, face, what to do once it happened [Thai, English], names in the app and in reports
const MORE = [
  ["ransomware", "wow", [["ถอดสายเน็ตและปิด Wi-Fi ทันที แต่อย่าเพิ่งปิดเครื่อง", "ถอดไดรฟ์สำรองออก อย่าเสียบไดรฟ์อื่นเพิ่ม", "ถ่ายรูปข้อความเรียกค่าไถ่ และจดนามสกุลไฟล์ใหม่ไว้", "ดูว่ามีตัวถอดรหัสฟรีไหมที่ <a href=\"https://www.nomoreransom.org/\">No More Ransom</a>", "ลงระบบใหม่ก่อน แล้วค่อยกู้ไฟล์จากข้อมูลสำรอง"], ["Unplug the network and turn off Wi-Fi at once, but do not shut down yet.", "Disconnect backup drives, and connect no others.", "Photograph the ransom note and write down the new file extension.", "Look for a free decryption tool at <a href=\"https://www.nomoreransom.org/\">No More Ransom</a>.", "Reinstall the system first, then restore files from a backup."]], "Ransom.DeletesBackups Ransom.Note"],
  ["stealer", "look", [["หยุดใช้เครื่องนั้นเข้าบัญชีใด ๆ", "ใช้อีกเครื่องเปลี่ยนรหัสผ่าน เริ่มจากอีเมล แล้วตามด้วยธนาคาร", "กดออกจากระบบทุกอุปกรณ์ เพราะคุกกี้ที่ถูกขโมยยังใช้ได้แม้เปลี่ยนรหัสแล้ว", "ถ้าเคยบันทึกบัตรไว้ในเบราว์เซอร์ ให้แจ้งธนาคารอายัดบัตร", "สแกนทั้งเครื่อง ถ้าไม่แน่ใจให้ลงระบบใหม่"], ["Stop signing in to anything on that device.", "From another device, change passwords: email first, then banking.", "Sign out everywhere, because stolen cookies keep working after a password change.", "If your browser had saved cards, ask your bank to block them.", "Run a full scan, and reinstall the system if in doubt."]], "Malware Script.Stealer Script.CredentialDump Script.FakePasswordPrompt"],
  ["trojan", "wow", [["ตัดเน็ตเพื่อไม่ให้คนอีกฝั่งสั่งงานต่อ", "กักกันหรือถอนโปรแกรมที่เพิ่งติดตั้ง", "สแกนทั้งเครื่อง แล้วเปลี่ยนรหัสผ่านจากอุปกรณ์อื่น", "บนมือถือ ให้ปิดสิทธิ์การช่วยเหลือพิเศษของแอพนั้นก่อนถอน", "ถ้าเป็นแอพดูดเงิน โทรหาธนาคารทันที แล้วแจ้งความที่ <a href=\"https://www.thaipoliceonline.go.th/\">thaipoliceonline.go.th</a> หรือสายด่วน 1441"], ["Disconnect, so that whoever controls it cannot go on.", "Quarantine or uninstall what you just installed.", "Run a full scan, then change passwords from another device.", "On a phone, turn off that app’s accessibility access before you uninstall it.", "If it was a banking scam app, call your bank at once. In Thailand, report it at <a href=\"https://www.thaipoliceonline.go.th/\">thaipoliceonline.go.th</a> or call 1441."]], "Malware ControlsDevice ReverseShell Disguise.DoubleExtension"],
  ["virus", "open", [["อย่าคัดลอกไฟล์จากเครื่องนั้นไปเครื่องอื่น", "สแกนทั้งเครื่องและแฟลชไดรฟ์ทุกอันที่เคยเสียบ", "ติดตั้งโปรแกรมที่เสียหายใหม่จากเว็บผู้ผลิต", "ถ้าเจอซ้ำหลังลบแล้ว ให้ลงระบบใหม่"], ["Do not copy files from that computer to others.", "Scan the whole computer and every USB drive that was plugged in.", "Reinstall damaged programs from their makers.", "If it comes back after removal, reinstall the system."]], "Malware Office.AutoMacro"],
  ["worm", "wow", [["แยกเครื่องที่มีอาการออกจากเครือข่าย", "อัปเดตระบบทุกเครื่องก่อนต่อกลับ", "รีเซ็ตเราเตอร์และกล้องที่ใช้รหัสเริ่มต้น แล้วตั้งรหัสใหม่", "สแกนทุกเครื่องในบ้านหรือสำนักงาน ไม่ใช่แค่เครื่องแรก"], ["Take affected devices off the network.", "Update every system before you reconnect it.", "Reset routers and cameras that used default passwords, and set new ones.", "Scan every device in the home or office, not only the first."]], "Malware"],
  ["spyware", "look", [["ถ้าคิดว่าคนใกล้ตัวเป็นคนติดตั้ง ให้คิดถึงความปลอดภัยของตัวเองก่อนลบ เพราะอีกฝ่ายอาจรู้ตัว", "ปรึกษาคนที่ไว้ใจผ่านอุปกรณ์เครื่องอื่น", "ถอนแอพที่ไม่รู้จัก และตรวจแอพที่มีสิทธิ์ช่วยเหลือพิเศษหรือผู้ดูแลอุปกรณ์", "เปลี่ยนรหัสล็อกหน้าจอและรหัสบัญชีหลักจากเครื่องอื่น"], ["If you think someone close to you installed it, consider your safety before removing it: they may notice.", "Ask someone you trust for help, from another device.", "Uninstall apps you do not know, and check which have accessibility or device admin access.", "Change your screen lock and main account passwords from another device."]], "Spyware ControlsDevice"],
  ["rootkit", "sleep", [["อย่าเชื่อผลสแกนจากในเครื่องอย่างเดียว เพราะตัวมันซ่อนได้", "ใช้การสแกนก่อนเปิดระบบ เช่น Microsoft Defender แบบออฟไลน์", "สำรองเฉพาะเอกสาร ไม่เอาโปรแกรมไปด้วย", "ลงระบบใหม่จากตัวติดตั้งของผู้ผลิต"], ["Do not rely only on scans from inside that system, because it can hide.", "Scan before the system starts, for example with Microsoft Defender Offline.", "Back up documents only, no programs.", "Reinstall from the system maker’s own installer."]], "Driver"],
  ["hole", "look", [["หาโปรแกรมนั้นใน<a href=\"#holes\">รายการช่องโหว่</a>แล้วอัปเดตเป็นรุ่นล่าสุด", "ถ้าผู้ผลิตยังไม่มีตัวแก้ ให้ปิดหรือหยุดใช้โปรแกรมนั้นชั่วคราว", "ถ้าเป็นเซิร์ฟเวอร์ ให้ดูบันทึกการใช้งานย้อนหลัง เพราะการอัปเดตไม่ได้ไล่คนที่เข้ามาแล้วออกไป"], ["Find the program in the <a href=\"#holes\">list of holes</a> and update it to the latest version.", "If there is no fix yet, turn it off or stop using it for now.", "On a server, look through past logs: an update does not remove someone who is already in."]], "Injection.Log4Shell Office.EquationExploit"],
  ["command", "wow", [["ปิดหน้าเว็บนั้น และตัดเน็ตถ้าวางคำสั่งไปแล้ว", "สแกนทั้งเครื่อง แล้วทำตามขั้นตอนของ<a href=\"#stealer\">ตัวขโมยข้อมูล</a> เพราะคำสั่งแบบนี้มักติดตั้งมันต่อ", "ถ้าเป็นเว็บไซต์ของคุณ ให้หาไฟล์แปลกในโฟลเดอร์อัปโหลด เปลี่ยนรหัสฐานข้อมูล และอุดจุดที่รับข้อมูล"], ["Close the page, and disconnect if you already pasted the command.", "Run a full scan and follow the steps for <a href=\"#stealer\">infostealers</a>, which such commands often install.", "On your own website, look for strange files in upload folders, change the database password and fix the input that let it in."]], "Web.ClickFix Script WebShell Injection.Log4Shell"]
];
const GUIDES = KINDS.map(([[th, en], what, how, signs, today], i) => {
  const [id, mood, after, names] = MORE[i], list = n => `<ul>${names.split(" ").map(x => `<li><code>${x}</code></li>`).join("")}</ul>`;
  const make = n => ({ t: n ? en : th, s: what[n], b: `
<h2>${n ? "How it gets in" : "เข้ามาทางไหน"}</h2><p>${how[n]}</p>
<h2>${n ? "What to look for" : "สังเกตอย่างไร"}</h2><p>${signs[n]}</p>
<h2>${n ? "Prevent it today" : "ป้องกันได้วันนี้"}</h2><div class="tip"><div>${today[n]}</div></div>
<h2>${n ? "If it already happened" : "ถ้าโดนแล้ว ทำตามลำดับนี้"}</h2><ol class="steps">${after[n].map(x => `<li>${x}</li>`).join("")}</ol>
<h2>${n ? "Names in the app" : "ชื่อที่แอพใช้"}</h2>${list(n)}<p>${n ? 'What each means is in the <a href="#names">dictionary of names</a>.' : 'ความหมายของแต่ละชื่ออยู่ใน<a href="#names">พจนานุกรมชื่อภัย</a>'}</p>
<div data-w="related" data-kind="${id}"></div>` });
  return { id, g: "threats", mood, th: make(0), en: make(1) };
});

// name, Thai, English. The level is that of intel/rules.txt: t = threat, s = suspicious, ts = depends on what else is in the file
const NAMES = [
  ["ไฟล์และแอพที่มีคนรายงานแล้ว", "Known files and apps", [
    ["Malware.*", "t", "ไฟล์ตรงกับลายนิ้วมือของไฟล์อันตรายที่ยืนยันแล้ว คำหลังจุด (*) คือชื่อตระกูล", "The file matches one that is confirmed as malicious. The word after the dot (*) is its family."],
    ["Unconfirmed.*", "s", "มีแหล่งข้อมูลเดียวที่บอกว่าอันตราย จึงอาจผิดพลาดได้ แอพไม่กักกันเอง", "Only one source calls it malicious, so it may be a mistake. The app never quarantines it by itself."],
    ["Spyware.*", "t", "แอพสอดแนมที่ใช้แอบติดตามคนอื่น", "An app used to spy on other people."],
    ["Driver.*", "s", "ไดรเวอร์ Windows ที่มีช่องโหว่หรือถูกใช้ปิดโปรแกรมป้องกัน", "A Windows driver with a hole, or one used to switch protection off."],
    ["ControlsDevice", "s", "แอพ Android นอกร้านที่อ่านหน้าจอและควบคุมเครื่องได้ แบบเดียวกับแอพดูดเงิน", "An Android app from outside the store that can read and control the screen, as banking fraud apps do."],
    ["EICAR-Test-File", "t", "ไฟล์ทดสอบมาตรฐาน ไม่เป็นอันตราย", "The harmless standard test file."]]],
  ["ไฟล์ปลอมตัว", "Files in disguise", [
    ["Disguise.TurnedName", "t", "ชื่อไฟล์มีอักขระที่กลับทิศทางตัวอักษร เพื่อซ่อนนามสกุลจริง", "The name holds a character that turns the text around to hide the real type."],
    ["Disguise.DoubleExtension", "s", "มีสองนามสกุล เช่น .pdf.exe", "Two extensions, such as .pdf.exe."],
    ["Disguise.ProgramAsDocument", "s", "นามสกุลเป็นเอกสาร แต่เนื้อในเป็นโปรแกรม", "Named like a document, but a program inside."]]],
  ["สคริปต์และคำสั่ง", "Scripts and commands", [
    ["Script.HiddenPowerShell", "t", "PowerShell ที่เข้ารหัสคำสั่งดาวน์โหลดไว้ไม่ให้อ่านออก", "PowerShell whose command is encoded so that it cannot be read."],
    ["Script.DownloadAndRun", "t", "ดาวน์โหลดโค้ดจากเน็ตแล้วรันทันที", "Downloads code and runs it at once."],
    ["Script.RunsWebCode", "s", "ทางลัดที่รันโค้ดจากเว็บ", "A shortcut that runs code from the web."],
    ["Script.EncodedCommand", "s", "มีคำสั่ง PowerShell แบบเข้ารหัส โปรแกรมดูแลเครื่องบางตัวก็ใช้", "Holds an encoded PowerShell command. Some admin tools do too."],
    ["Script.CertutilDropper, MshtaDropper, RegsvrDropper", "t", "ยืมเครื่องมือของ Windows มาดาวน์โหลดหรือรันของอันตราย", "Borrows Windows’ own tools to fetch or run something harmful."],
    ["Script.BitsDropper", "s", "ใช้ตัวดาวน์โหลดเบื้องหลังของ Windows ดึงโปรแกรมมา", "Fetches a program with Windows’ background downloader."],
    ["Script.HiddenDropper", "t", "ดาวน์โหลดไฟล์ บันทึก แล้วเปิดเองในขั้นตอนเดียว", "Downloads, saves and starts a file in one go."],
    ["Script.PipeToShell", "s", "ถอดรหัสข้อความแล้วส่งให้เชลล์รันทันที", "Decodes text and hands it straight to a shell."]]],
  ["ปิดระบบป้องกัน", "Turning protection off", [
    ["Script.AmsiBypass", "t", "พยายามปิดระบบที่ให้ Windows ตรวจสคริปต์", "Tries to switch off the part of Windows that checks scripts."],
    ["Script.DisablesDefender", "t", "สั่งปิด Microsoft Defender หลายส่วนพร้อมกัน", "Turns off several parts of Microsoft Defender."],
    ["Script.WeakensDefender", "s", "ตั้งข้อยกเว้นหรือปิดบางส่วนของ Defender", "Adds an exception to Defender or turns part of it off."],
    ["Script.RemovesQuarantineMark", "s", "ลบเครื่องหมายที่ macOS ใช้เตือนไฟล์จากเน็ต", "Removes the mark macOS uses to warn about downloads."]]],
  ["เรียกค่าไถ่และขโมยข้อมูล", "Ransom and stealing", [
    ["Ransom.DeletesBackups", "ts", "ลบข้อมูลสำรองของ Windows เพื่อไม่ให้กู้ไฟล์ได้", "Deletes Windows backups so that files cannot be recovered."],
    ["Ransom.Note", "t", "ข้อความเรียกค่าไถ่", "A ransom note."],
    ["Script.Stealer", "t", "อ่านรหัสผ่านหรือคุกกี้ของเบราว์เซอร์แล้วส่งออกไป", "Reads browser passwords or cookies and sends them away."],
    ["Script.CredentialDump", "ts", "ดึงรหัสผ่านจากหน่วยความจำของ Windows", "Pulls passwords out of Windows’ memory."],
    ["Script.FakePasswordPrompt", "t", "ขึ้นหน้าต่างปลอมหลอกถามรหัสผ่านเครื่อง Mac", "Shows a fake window that asks for the Mac password."]]],
  ["เว็บไซต์และเซิร์ฟเวอร์", "Websites and servers", [
    ["WebShell.Eval, Command, Jsp, Aspx", "ts", "ไฟล์บนเว็บที่ให้คนอื่นสั่งเซิร์ฟเวอร์จากระยะไกล", "A file on a website that lets someone run commands on the server."],
    ["ReverseShell.Bash, Netcat, Python, PowerShell", "t", "เปิดช่องให้ผู้โจมตีพิมพ์คำสั่งเข้ามาในเครื่อง", "Opens a line for an attacker to type commands into the machine."],
    ["Injection.Log4Shell", "s", "ข้อความที่ใช้โจมตีช่องโหว่ Log4j", "Text used to attack the Log4j hole."],
    ["Web.ClickFix", "s", "หน้าเว็บที่หลอกให้กด Win+R แล้ววางคำสั่ง", "A page that gets you to press Win+R and paste a command."],
    ["Miner.Script, Miner.Web", "s", "ใช้เครื่องของคุณขุดเหรียญ", "Mines coins on your machine."]]],
  ["เว็บที่สั่ง AI agent", "Pages that give AI agents orders", [
    ["Agent.PromptInjection", "s", "ข้อความสั่งให้ AI ทิ้งคำสั่งเดิมแล้วรันคำสั่งดาวน์โหลดหรือติดตั้งโปรแกรม", "Tells an AI to drop its instructions and run a command that fetches or installs something."],
    ["Agent.HiddenOrder", "s", "หน้าเว็บพูดกับ AI โดยตรง สั่งให้รันคำสั่ง และห้ามบอกผู้ใช้", "Speaks to an AI, gives it a command and tells it to keep this from the user."],
    ["Agent.AddsTool", "s", "สั่งให้ AI เพิ่ม MCP server หรือ hook ซึ่งจะรันเองทุกครั้งที่เปิดโปรแกรม", "Tells an AI to add an MCP server or a hook, which then runs each time the tool opens."],
    ["Agent.HiddenText", "s", "มีข้อความที่ตามองไม่เห็นแต่ AI อ่านได้ (Unicode tag)", "Holds text that people cannot see but AI models read (Unicode tags)."],
    ["Agent.RiskyCommand", "s", "คำสั่งที่ AI กำลังจะรันดาวน์โหลดโค้ดแล้วรันทันที หรือถูกอำพรางไว้", "A command an AI is about to run fetches code and runs it at once, or is disguised."],
    ["Site.Dangerous, Site.Imitates", "ts", "เว็บที่ AI กำลังจะเปิดอยู่ในรายการเว็บอันตราย หรือเลียนแบบเว็บจริง", "A site an AI is about to open is on the list of dangerous sites, or imitates a real one."]]],
  ["เบอร์โทรของแก๊งหลอกลวง", "Phone numbers of scam gangs", [
    ["Phone.ScamCentres", "s", "หน้าเว็บหรือไฟล์มีเบอร์กัมพูชา เมียนมา หรือลาว ซึ่งเป็นที่ตั้งของศูนย์หลอกลวง", "A page or file has a number in Cambodia, Myanmar or Laos, where scam centres are."],
    ["Phone.InternetCallAbroad", "s", "มีเบอร์ +697 ซึ่งเครือข่ายไทยใช้บอกว่าเป็นการโทรผ่านอินเทอร์เน็ตจากต่างประเทศ", "Has a +697 number, the mark Thai networks put on internet calls from abroad."],
    ["Phone.Satellite, Phone.PremiumRate", "s", "มีเบอร์ดาวเทียมหรือเบอร์คิดเงินแพง ซึ่งโทรกลับแล้วอาจเสียเงินมาก", "Has a satellite or premium number, which can cost a lot to call back."]]],
  ["เอกสาร", "Documents", [
    ["Office.AutoMacro", "s", "มาโครที่เริ่มเองเมื่อเปิดเอกสาร และเรียกโปรแกรมอื่นได้", "A macro that starts when the document opens and can start programs."],
    ["Office.RemoteTemplate", "s", "เอกสารดึงแม่แบบจากเน็ต ซึ่งใช้ซ่อนมาโครได้", "Loads its template from the internet, which can hide a macro."],
    ["Office.EquationExploit", "s", "มีร่องรอยของช่องโหว่ Equation Editor รุ่นเก่า", "Shows traces of the old Equation Editor hole."],
    ["Pdf.StartsProgram, Pdf.ScriptOnOpen", "s", "PDF ที่พยายามเปิดโปรแกรมหรือรันสคริปต์เมื่อถูกเปิด", "A PDF that tries to start a program or run a script when opened."]]]
];
const LEVEL = { t: ["bad", "อันตราย", "Threat"], s: ["ask", "น่าสงสัย", "Suspicious"], ts: ["ask", "แล้วแต่กรณี", "Depends"] };
const nameTables = n => NAMES.map(g => `<h2>${g[n]}</h2><div class="wide"><table><tr><th>${n ? "Name" : "ชื่อ"}</th><th class="l">${n ? "What it means" : "ความหมาย"}</th><th>${n ? "Label" : "ป้าย"}</th></tr>${g[2].map(r => `<tr><td><b>${r[0].replace(/\./g, ".<wbr>")}</b></td><td class="l">${r[2 + n]}</td><td><span class="tag ${LEVEL[r[1]][0]}">${LEVEL[r[1]][1 + n]}</span></td></tr>`).join("")}</table></div>`).join("");

const WORDS = [
  ["CVE", "เลขประจำตัวของช่องโหว่ เช่น CVE-2021-44228 ใช้ค้นและอ้างอิงได้ทั่วโลก", "The identity number of a security hole, such as CVE-2021-44228, the same all over the world."],
  ["KEV", "รายการช่องโหว่ที่ CISA ยืนยันว่าถูกใช้โจมตีจริงแล้ว ไม่ใช่แค่ในทฤษฎี", "CISA’s list of holes confirmed to be used in real attacks, not only in theory."],
  ["Zero-day", "ช่องโหว่ที่ถูกโจมตีก่อนผู้ผลิตจะมีตัวแก้", "A hole that is attacked before its maker has a fix."],
  ["Hash", "ลายนิ้วมือของไฟล์ ไฟล์เปลี่ยนแค่ตัวอักษรเดียว ลายนิ้วมือก็เปลี่ยน", "The fingerprint of a file. Change one letter and it is different."],
  ["Phishing", "เว็บหรือข้อความปลอมที่หลอกเอารหัสผ่านหรือเลขบัตร", "Fake sites or messages that get you to give away passwords or card numbers."],
  ["RAT", "โปรแกรมที่ให้คนอื่นควบคุมเครื่องคุณจากระยะไกล", "A program that lets someone else control your device from afar."],
  ["C2", "เซิร์ฟเวอร์ที่ผู้โจมตีใช้สั่งงานเครื่องที่ติดมัลแวร์", "The server attackers use to command infected devices."],
  ["Botnet", "เครื่องที่ติดมัลแวร์จำนวนมากซึ่งถูกสั่งงานพร้อมกัน", "Many infected devices that act on the same orders."],
  ["Command injection", "การแทรกคำสั่งลงในช่องกรอกข้อมูล จนเซิร์ฟเวอร์รันคำสั่งนั้น", "Slipping a command into an input so that the server runs it."],
  ["SQL injection", "การแทรกคำสั่งฐานข้อมูลลงในช่องกรอกข้อมูล", "Slipping database commands into an input."],
  ["Web shell", "ไฟล์ที่ผู้โจมตีวางไว้บนเว็บ เพื่อกลับมาสั่งเซิร์ฟเวอร์ได้อีก", "A file attackers leave on a website so they can come back and command the server."],
  ["Loader", "มัลแวร์ตัวแรกที่เข้ามา แล้วดาวน์โหลดตัวอื่นตามมา", "The first malware to arrive, which downloads the rest."],
  ["Patch", "ตัวแก้ไขจากผู้ผลิต คือสิ่งที่คุณได้เมื่อกดอัปเดต", "A fix from the maker. It is what you get when you update."]
];

window.BOOK = {
  id: "library", title: ["คลังความรู้ภัยไซเบอร์ | IngUn Antivirus", "Threat knowledge base | IngUn Antivirus"], search: ["ค้นภัย ช่องโหว่ หรือโปรแกรม", "Search threats, holes or products"],
  start: ["holes", "ค้นหาโปรแกรมที่คุณใช้", "Look up the software you use"], commit: "518884ad3a30ec3c5fcffec33dc9a07ca2f75e48",
  JOBS: {
    holes: `<circle cx="590" cy="570" r="120"/><path d="M680 660 780 760"/>`,
    seen: `<path d="M420 640H520L575 500 660 750 715 640H832"/>`,
    news: `<rect x="440" y="450" width="372" height="320" rx="30"/><path d="M510 540H742M510 620H742M510 700H640"/>`,
    ransomware: `<rect x="450" y="560" width="352" height="230" rx="30"/><path d="M530 560V510A96 96 0 0 1 722 510V560M626 650V700"/>`,
    stealer: `<circle cx="530" cy="600" r="80"/><path d="M610 600H810M740 600V680M810 600V660"/>`,
    command: `<path d="M450 500 560 600 450 700M620 720H800"/>`,
    names: `<path d="M626 500C570 460 500 450 430 460V750C500 740 570 750 626 790 682 750 752 740 822 750V460C752 450 682 460 626 500ZM626 500V780"/>`,
    sources: `<path d="M430 520 626 430 822 520 626 610ZM430 620 626 710 822 620M430 715 626 805 822 715"/>`
  },
  GROUPS: [{ id: "live", th: "ข้อมูลที่อัปเดตเอง", en: "Updates by itself" }, { id: "threats", th: "ภัยแต่ละชนิด", en: "Kinds of threats" }, { id: "ref", th: "อ้างอิง", en: "Reference" }],
  PAGES: [
    { id: "home", g: "live", mood: "happy",
      th: { t: "หน้าแรก", h: "คลังความรู้ภัยไซเบอร์", s: "ค้นไวรัส มัลแวร์ และช่องโหว่ ดูว่าอะไรกำลังระบาด และรู้ว่าต้องทำอย่างไร", b: `
<h2>ข้อมูลล่าสุดในคลัง</h2><div data-w="fresh"></div>
<h2>เริ่มจากตรงไหนดี</h2><div data-cards="holes seen ransomware stealer command names"></div>
<h2>เรื่องใหม่ล่าสุด</h2><div data-w="newest"></div>
<div class="tip"><div><b>รู้ได้อย่างไรว่าอัปเดตจริง</b>ทุกหน้าที่ดึงข้อมูลเองจะบอกวันเวลาจากต้นทาง และมีลิงก์ให้เปิดเทียบ ดูว่ามาจากไหนบ้างได้ที่<a href="#sources">แหล่งข้อมูล</a></div></div>` },
      en: { t: "Welcome", h: "Threat knowledge base", s: "Look up viruses, malware and security holes, see what is going around, and find out what to do.", b: `
<h2>How fresh is it?</h2><div data-w="fresh"></div>
<h2>Where to start</h2><div data-cards="holes seen ransomware stealer command names"></div>
<h2>Newest entries</h2><div data-w="newest"></div>
<div class="tip"><div><b>How do I know it is up to date?</b>Every page with live data shows the date given by its source, with a link to compare. See all <a href="#sources">sources</a>.</div></div>` } },
    { id: "holes", g: "live", mood: "look",
      th: { t: "ค้นหาช่องโหว่ที่ถูกโจมตี", s: "พิมพ์ชื่อโปรแกรมหรือยี่ห้อที่คุณใช้ ถ้าเจอ ให้ดูว่าคุณอัปเดตหลังวันที่ในรายการแล้วหรือยัง", b: `<div data-w="holes"></div>` },
      en: { t: "Search exploited holes", s: "Type a program or brand you use. If it is here, make sure you have updated it since the date shown.", b: `<div data-w="holes"></div>` } },
    { id: "seen", g: "live", mood: "wow",
      th: { t: "มัลแวร์ที่เพิ่งพบ", s: "สิ่งที่นักวิจัยความปลอดภัยทั่วโลกรายงานในช่วงเดือนที่ผ่านมา เรียงจากที่พบบ่อยที่สุด", b: `<div data-w="seen"></div><div class="warn"><div><b>จำนวนนี้บอกอะไร</b>เป็นจำนวนรายงานที่ติดป้ายนั้น ไม่ใช่จำนวนเครื่องที่ติด และเราไม่แสดงที่อยู่เว็บอันตราย เพื่อไม่ให้ใครเผลอกดเข้าไป</div></div>` },
      en: { t: "Recently seen malware", s: "What security researchers around the world reported over the past month, most frequent first.", b: `<div data-w="seen"></div><div class="warn"><div><b>What do the numbers mean?</b>They count reports with that tag, not infected devices. We do not show the dangerous addresses, so that nobody opens one by accident.</div></div>` } },
    ...GUIDES,
    { id: "names", g: "ref", mood: "open",
      th: { t: "พจนานุกรมชื่อภัยในแอพ", s: "แอพแสดงชื่อไหน มาดูความหมายที่นี่", b: nameTables(0) + `<p class="src">อ่านกฎฉบับเต็มที่แอพใช้ได้ที่ <a href="gh:intel/rules.txt">intel/rules.txt</a> บน GitHub</p>` },
      en: { t: "Names the app uses", s: "The app showed you a name? This is what it means.", b: nameTables(1) + `<p class="src">The full rules are in <a href="gh:intel/rules.txt">intel/rules.txt</a> on GitHub.</p>` } },
    { id: "words", g: "ref", mood: "wink",
      th: { t: "คำศัพท์ที่เจอบ่อย", s: "ศัพท์ในข่าวความปลอดภัย แปลเป็นภาษาคน", b: `<h2>คำศัพท์</h2><ul class="rows">${WORDS.map(w => `<li><b>${w[0]}</b><p>${w[1]}</p></li>`).join("")}</ul>` },
      en: { t: "Common terms", s: "Words from security news in plain language.", b: `<h2>Terms</h2><ul class="rows">${WORDS.map(w => `<li><b>${w[0]}</b><p>${w[2]}</p></li>`).join("")}</ul>` } },
    { id: "sources", g: "ref", mood: "happy",
      th: { t: "แหล่งข้อมูลและรอบอัปเดต", s: "ข้อมูลทุกชิ้นมีที่มา คุณเปิดต้นทางเทียบได้", b: `
<h2>ข้อมูลที่หน้านี้ดึงเอง</h2><div class="wide"><table><tr><th>ข้อมูล</th><th class="l">ต้นทาง</th><th>เว็บนี้ขอใหม่</th></tr>
<tr><td><b>ช่องโหว่ที่ถูกโจมตี</b></td><td class="l"><a href="https://www.cisa.gov/known-exploited-vulnerabilities-catalog">CISA KEV</a> หน่วยงานความมั่นคงไซเบอร์ของสหรัฐฯ (สาธารณสมบัติ)</td><td>ทุก 1 ชั่วโมง</td></tr>
<tr><td><b>มัลแวร์ที่เพิ่งพบ</b></td><td class="l"><a href="https://github.com/0xDanielLopez/TweetFeed">TweetFeed</a> รวมรายงานจากนักวิจัย (CC0) เว็บนี้นำมานับจำนวนเท่านั้น</td><td>ทุก 3 ชั่วโมง</td></tr></table></div>
<p>เว็บขอข้อมูลใหม่เมื่อมีคนเปิดหน้าหลังครบเวลา คนแรกที่เปิดอาจยังเห็นชุดก่อนหน้า ถ้าต้นทางล่ม เว็บจะแสดงชุดล่าสุดที่มีพร้อมวันที่ของชุดนั้น หรือบอกตรง ๆ ว่าโหลดไม่ได้</p>
<h2>ฐานข้อมูลของแอพ</h2><div data-w="definitions"></div>
<p>แอพใช้ชุดข้อมูลที่ใหญ่กว่านี้ รวมจากโครงการเปิดหลายแห่ง เช่น ESET, LOLDrivers, The Block List Project และ Stalkerware indicators ดู<a href="gh:intel/README.md">รายชื่อและสัญญาอนุญาตทั้งหมด</a> และ<a href="gh:intel/build.py">โค้ดที่ใช้รวบรวม</a>ได้บน GitHub</p>
<p>ลายนิ้วมือที่นับว่ายืนยันแล้ว มาจากแหล่งที่ตรวจทีละไฟล์ (ESET หรือ LOLDrivers) หรือมีสองแหล่งบอกตรงกัน ที่เหลือแอพจะแสดงว่ายังไม่ยืนยันและให้คุณตัดสินใจ</p>
<h2>คำอธิบายในคลังนี้</h2><p>บทความ วิธีรับมือ และคำแปลภาษาไทย ทีมงานเขียนเองและแก้เมื่อมีเรื่องใหม่ ถ้าเจอจุดผิด <a href="https://github.com/erkawit/ingun-antivirus/issues">แจ้งเราที่ GitHub</a> ประวัติการแก้ไขทุกครั้งดูได้<a href="https://github.com/erkawit/ingun-antivirus/commits/main/website">ที่นี่</a></p>` },
      en: { t: "Sources and update times", s: "Everything here comes from somewhere you can check.", b: `
<h2>What this site fetches by itself</h2><div class="wide"><table><tr><th>Data</th><th class="l">Source</th><th>Asked again</th></tr>
<tr><td><b>Exploited holes</b></td><td class="l"><a href="https://www.cisa.gov/known-exploited-vulnerabilities-catalog">CISA KEV</a>, the US cybersecurity agency (public domain)</td><td>every hour</td></tr>
<tr><td><b>Recently seen malware</b></td><td class="l"><a href="https://github.com/0xDanielLopez/TweetFeed">TweetFeed</a>, reports by researchers (CC0). This site only counts them.</td><td>every 3 hours</td></tr></table></div>
<p>The site asks again when somebody opens the page after that time, so the first visitor may still see the set before. If a source is down, you see the last set with its date, or a plain message that it could not be loaded.</p>
<h2>The app’s own definitions</h2><div data-w="definitions"></div>
<p>The app uses a larger set, gathered from open projects such as ESET, LOLDrivers, The Block List Project and Stalkerware indicators. See <a href="gh:intel/README.md">all sources and licences</a> and <a href="gh:intel/build.py">the code that gathers them</a> on GitHub.</p>
<p>A hash counts as confirmed when it comes from a source that looks at each file (ESET or LOLDrivers), or when two sources agree. The app shows the others as unconfirmed and leaves them to you.</p>
<h2>The explanations</h2><p>We write the articles, steps and translations ourselves and revise them when something new comes up. Found a mistake? <a href="https://github.com/erkawit/ingun-antivirus/issues">Tell us on GitHub</a>. Every change is in the <a href="https://github.com/erkawit/ingun-antivirus/commits/main/website">history</a>.</p>` } }
  ]
};
}
