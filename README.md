# IngUn Antivirus

โปรแกรมป้องกันไวรัสและมัลแวร์น้ำหนักเบาสำหรับ Windows, macOS, Linux และ Android ทำงานร่วมกับ [IngUn Browser](https://github.com/erkawit/ingun-browser)

## ทำอะไรได้บ้าง

- สแกนด่วน สแกนทั้งเครื่อง หรือลากไฟล์มาวาง รวมถึงไฟล์ใน ZIP
- เฝ้าระวังไฟล์ใหม่ในดาวน์โหลด เดสก์ท็อป และรายการที่เปิดพร้อมเครื่อง แล้วกักกันไฟล์อันตราย (Windows, macOS และ Linux)
- ตรวจ Thumbdrive, External Drive และแผ่นดิสก์ทันทีที่เสียบ หรือให้ถามก่อน และมีรายการไดรฟ์ให้เลือกสแกน
- จับไวรัสที่ซ่อนไฟล์ใน flash drive แล้ววางทางลัดหรือโปรแกรมปลอมแทน และมีปุ่มแสดงไฟล์ที่ถูกซ่อน (บน Android แจ้งเตือนได้ แต่แสดงไฟล์ที่ซ่อนไม่ได้)
- ตรวจเชิงลึก: ดูงานตั้งเวลา service ไดรเวอร์ และจุดอื่นที่มัลแวร์ใช้ฝังตัว พร้อมบอกว่าอะไรเรียกไฟล์นั้น บน Android ดูร่องรอยการรูท แอปผู้ดูแลเครื่อง และแอปที่ซ่อนตัว โหมดนี้รายงานอย่างเดียว ไม่ลบหรือแก้อะไร
- สแกนจากเมนูคลิกขวาของไฟล์ โฟลเดอร์ ไดรฟ์ และหน้าจอหลักของ Windows และสแกนเองทุกวันหรือทุกสัปดาห์
- ประวัติว่าตรวจอะไร พบอะไร และจัดการอย่างไร
- รู้จักไฟล์อันตรายจากลายนิ้วมือ และจับพฤติกรรมของสคริปต์ เว็บเชลล์ การฉีดคำสั่ง มาโคร และไฟล์ปลอมนามสกุลที่ยังไม่มีใครรู้จัก
- ตรวจว่าระบบและโปรแกรมในเครื่องมีช่องโหว่ที่ผู้โจมตีใช้จริงหรือไม่ พร้อมลิงก์ไปอัปเดต
- ค้นช่องโหว่ที่ถูกโจมตีทั่วโลกจาก CISA และอ่านหัวข้อข่าวความปลอดภัยไอที
- ฐานข้อมูลอัปเดตเอง และแจ้งแอปรุ่นใหม่ให้อัปเดตได้ในแอป
- เป็นส่วนเสริมของ IngUn Browser: กั้นเว็บอันตรายและตรวจไฟล์ที่ดาวน์โหลด
- กันเว็บหลอกที่สั่ง AI agent ให้ติดตั้งมัลแวร์: ตรวจหน้าเว็บและไฟล์คำสั่งที่ซ่อนคำสั่งถึง AI (รวมถึงตัวอักษรที่มองไม่เห็น) ตรวจเชิงลึกแสดง MCP server และ hook ที่ Claude, Claude Code, Cursor, Windsurf, VS Code, Gemini CLI และ Codex เปิดเองทุกครั้ง และให้ AI agent ถามแอปก่อนรันคำสั่งหรือเปิดเว็บได้ (ดูหัวข้อ AI agents ด้านล่าง)
- เตือนเบอร์โทรของแก๊งหลอกลวงในหน้าเว็บ ไฟล์ข้อความ และโน้ต เช่น เบอร์ +697 (โทรผ่านอินเทอร์เน็ตจากต่างประเทศ) เบอร์กัมพูชา เมียนมา ลาว เบอร์ดาวเทียม และเบอร์คิดเงินแพง ใช้กฎชุดเดียวกับ [IngUn Call](https://github.com/erkawit/IngUn-Call) และอัปเดตมากับฐานข้อมูล แอปแค่ถาม ไม่กักกันไฟล์ (ยังไม่มีบน Android)
- Android: ตรวจแอปที่ติดตั้ง แอปสอดแนม สิทธิ์ที่เสี่ยง ไฟล์ในเครื่อง การ์ดหน่วยความจำ และไฟล์ที่ดาวน์โหลดใหม่

ทุกอย่างตรวจในเครื่อง ไม่มีไฟล์หรือประวัติเว็บถูกส่งออกไป

แอปรับเฉพาะอัปเดตและฐานข้อมูลที่มีลายเซ็นของโครงการ วิธีป้องกันตัวเอง วิธีตรวจที่มาของตัวติดตั้ง และช่องทางแจ้งช่องโหว่อยู่ใน [SECURITY.md](SECURITY.md)

## ข้อจำกัด

- ไม่มีโปรแกรมใดรู้จักมัลแวร์ได้ครบ โปรแกรมนี้เสริมการป้องกันของระบบ จึงควรเปิด Microsoft Defender หรือการป้องกันของ macOS ไว้ด้วย
- ตรวจไฟล์ทันทีหลังจากไฟล์ถูกเขียนเสร็จ ไม่ได้ขวางในเคอร์เนลก่อนไฟล์ถูกเปิด
- ตรวจเชิงลึกเห็นเท่าที่ระบบยอมให้แอปเห็น จึงรับประกันไม่ได้ว่าจะพบรูทคิต มัลแวร์ในเฟิร์มแวร์ หรือมัลแวร์ที่อยู่ในหน่วยความจำอย่างเดียว
- ไม่อ่านไฟล์ที่ใหญ่กว่า 300 MB และไม่เปิดดูในไฟล์บีบอัดแบบอื่นนอกจาก ZIP
- ไดรฟ์ภายนอกถูกตรวจตอนที่เสียบ ไฟล์ที่คัดลอกลงไดรฟ์หลังจากนั้นจะไม่ถูกตรวจจนกว่าจะสแกนอีกครั้ง เพื่อให้ถอดไดรฟ์ได้ตลอด
- บน Windows 11 เมนูคลิกขวาอยู่ใน "แสดงตัวเลือกเพิ่มเติม" เพราะเมนูแบบใหม่รับเฉพาะแอปที่มีใบรับรอง
- Linux ต้องมี WebKitGTK 4.1 ซึ่งมีใน Ubuntu 22.04, Debian 12, Fedora 36 ขึ้นไป และ Arch
- ตัวติดตั้งยังไม่ได้ลงลายเซ็นดิจิทัล Windows และ macOS จึงเตือนเมื่อเปิดครั้งแรก

## Development

| Folder | What |
|---|---|
| `intel/` | gathers the threat definitions, see [its README](intel/README.md) |
| `desktop/` | the app for Windows, macOS and Linux, in Rust with the web engine of the system (wry and tao) |
| `android/` | the app for Android, in Java without libraries |
| `keys/` | the public keys that the apps trust |
| `tools/` | makes the keys and signs new versions |
| `website/` | the presentation website |

```sh
python3 intel/build.py defs            # first, every app carries these files

cd desktop                             # on Linux: apt install libwebkit2gtk-4.1-dev
cargo test --features testing
cargo build --features testing && python3 tests/e2e.py target/debug/ingun-antivirus

cd android                             # needs JDK 17 or later and the Android SDK
./gradlew testDebugUnitTest assembleRelease
```

### Why it is light

The guard is a process without a window or web engine. It sleeps until the system reports a new file and reads the list of drives
every two seconds, which touches no disk. It runs with low priority,
and keeps only the list of hashes (about 2 MB) and the rules in memory. The window and the small alert window are processes of
their own that end when they are closed. Transfers use the curl of the system.

### The deep check

`desktop/src/starts.rs` lists what starts by itself, `deep.rs` judges it, and `ingun-antivirus --deep` prints the report. On Android it
is `Deep.java`. None of them may change anything: they only read, and the user decides. `desktop/src/usb.rs` and `Worms.java` know the
worms of thumb drives. They go by looks, so the guard reports what they find and never takes it away by itself.

### How IngUn Browser uses it

The app leaves `app.json` in its folder (`%LOCALAPPDATA%\IngUn Antivirus`, `~/Library/Application Support/IngUn Antivirus`) with
the path of the program. The browser searches `defs/sites.bin` there before it opens a site, and runs
`ingun-antivirus --check --take FILE` after a download. The "scan" button
of a download starts `IngUnAntivirus.exe --scan FILE`, and on macOS it opens the file with the app `com.ingun.antivirus`. The name in
`AppId` and these identifiers are how the browser finds the app, so they must not change. On Android the browser sends the file to
`MainActivity` and asks the content provider
`com.ingun.antivirus.guard`, which also gives it `/sites` and `/web`.

`web.json` in the same folder has the rules for sites that no list knows yet: names that deceivers imitate, their real addresses,
and whether the user wants strict protection. They come from `intel/web.json` with the definitions, so a new name reaches the apps
within hours. The browser applies them itself (`lookalike.rs` and `Lookalike.java`, the same files in both projects), so no address
leaves it. `intel/lookalike.json` has the cases that all versions are tested with.

### AI agents

An agent that reads the web for somebody can meet a page that gives it orders: run this command, add this MCP server,
open that site, and do not tell the user. It works with the rights of that person, so what it installs can control the
computer from then on. The app helps in three places, and sends nothing anywhere:

- Pages, notes (`.md`, `.mdc`, `.cursorrules`) and scripts: the rules `Agent.*` in `intel/rules.txt` find orders for
  agents with a command in them, and `rules::hidden_text` finds text in Unicode tags, which screens do not show but
  models read. These only ask the user, because articles about the attack quote the same words.
- The deep check lists the MCP servers and hooks of Claude, Claude Code, Cursor, Windsurf, VS Code, Gemini CLI and
  Codex (`desktop/src/agents.rs`), because they start again each time the tool opens. What nobody vouches for is shown;
  commands that fetch and run code, servers without encryption or on the list of dangerous sites, and variables that
  load other code are warned about.
- `ingun-antivirus --check-command TEXT`, `--check-site URL` and `--agent-hook` (`desktop/src/agent.rs`) let an agent
  ask before it acts. For Claude Code, a hook in `~/.claude/settings.json` stops threats and asks the user about what is
  only suspicious. The path is where the app is installed:

```json
{"hooks": {"PreToolUse": [{"matcher": "Bash|WebFetch|Write|Edit", "hooks": [{"type": "command", "command": "\"C:/Program Files/IngUn Antivirus/IngUnAntivirus.exe\" --agent-hook"}]}]}}
```

### Rights of the administrator

The app runs with the rights of the user. Only `desktop/src/helper.rs` has more: a copy of the program where only the administrator
can write, which the user allows once, at the installation. It deletes one file and ends: as a service that the app starts
(Windows), through launchd (macOS) or polkit (Linux, where the packages bring it). Any program of the user can ask it, so it scans the
file itself, with signed definitions, follows no links, and deletes nothing that is not a threat or suspicious. The copy stays the
same when the app is updated. Raise `VERSION` there when it has to change too, and the app asks for the rights again.

### Windows needs no extra runtime

`.cargo/config.toml` puts the C runtime of Visual Studio into the program. Without it the program needs
`VCRUNTIME140.dll` and `VCRUNTIME140_1.dll`, which a fresh Windows does not have, and Windows refuses to start it, even
the installer's screens. The computers of the workflow have the runtime, so `desktop/tests/imports.py` checks each build
for it.

### Releases and updates

Set the version in `desktop/Cargo.toml` and `android/app/build.gradle`, and describe it in `desktop/package/release.json` in Thai
and English. `safe` is the oldest version without a known security problem; older ones show the update as urgent. Then push
the tag `v<version>`. The workflow tests everything again and prepares a draft release with the files and `update.json`.

A person has to finish it, because the key for new versions is not on GitHub: open `tools/sign.html` from the disk, sign
`update.json`, add the resulting `update.signed` to the draft, and publish it as the latest release. The signature that the page
shows is enough too: `update.signed` is `update.json` with that line under it. The apps see nothing before that.
[SECURITY.md](SECURITY.md) explains the keys.

The apps look for a new version when they open (once an hour at most) and every 6 hours, over HTTPS only. They accept only a
list with the right signature (`desktop/src/signed.rs`), and install a file only if its size and SHA-256 are in it. As in IngUn Explorer, a window tells what is new, shows the download, which can go on in the background,
and asks before it installs.

The installers show the app's own screens (`desktop/src/setup.rs`, `desktop/ui/setup.*`). On Windows the setup program starts them and
then works without a window; `/VERYSILENT` skips them and `/CLASSIC=1` shows those of Inno Setup. On macOS the app shows them when it is
opened from the disk image, and copies itself to Applications.

### Linux

`desktop/package/linux.sh` makes a `.deb`, an `.rpm` and a `.tar.gz` with an installer for one user. They are built on Ubuntu 22.04,
because a program runs on systems that are newer than the one it was built on. The packages put a file `package` next to the
program, which says how it was installed, and so which file an update needs. An update of a package runs the program once more as
the administrator (`--install-package`). That part trusts nothing it is given and checks signature, version and hash again. The
app has no icon in the panel there, because not every desktop has a place for one.

### Signing the Android app

Without a key, each build is signed with a new debug key, and Android refuses to update an app signed with another key. A release
leaves the Android file out until these repository secrets are there: `INGUN_KEYSTORE_DATA` (the keystore in Base64),
`INGUN_KEYSTORE_PASSWORD` and `INGUN_KEY_ALIAS`. Use the same key as for IngUn Browser.
