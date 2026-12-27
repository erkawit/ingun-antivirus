# ความปลอดภัย

*[English below](#security)*

## พบช่องโหว่

แจ้งแบบส่วนตัวที่ **[Report a vulnerability](https://github.com/erkawit/ingun-antivirus/security/advisories/new)** เห็นเฉพาะผู้ดูแลโครงการ
อย่าเพิ่งเขียนรายละเอียดใน Issue จนกว่าจะมีรุ่นที่แก้แล้ว

บอกรุ่นของแอป ระบบที่ใช้ และวิธีทำให้เกิดปัญหา ถ้าเป็นไฟล์ที่ทำให้แอปทำงานผิด แนบมาใน ZIP ที่ตั้งรหัสผ่าน เราจะตอบโดยเร็วที่สุด แก้ในรุ่นใหม่
แล้วเปิดเผยพร้อมให้เครดิตถ้าคุณต้องการ

## แอปป้องกันตัวเองอย่างไร

โค้ดเปิดให้ตรวจได้ทั้งหมด ความปลอดภัยไม่ได้อยู่ที่การซ่อนโค้ด แต่อยู่ที่กุญแจลับซึ่งไม่อยู่ในโค้ด

- **แอปรุ่นใหม่** ต้องมีลายเซ็นจากกุญแจที่เก็บไว้นอก GitHub คนที่ยึดบัญชี GitHub ได้จึงส่งอัปเดตปลอมให้แอปที่ติดตั้งแล้วไม่ได้
- **ฐานข้อมูลไวรัส** ต้องมีลายเซ็นจากกุญแจอีกดอกที่ GitHub Actions ใช้ กุญแจนี้ลงลายเซ็นแอปรุ่นใหม่ไม่ได้
- **ไม่ถอยหลัง** แอปไม่รับรุ่นหรือฐานข้อมูลที่เก่ากว่าที่เคยเห็น
- **ตรวจที่มาได้** ตัวติดตั้งมีหลักฐานจาก GitHub ว่าสร้างจากโค้ดนี้จริง
- **สิทธิ์ผู้ดูแลระบบ** แอปทำงานด้วยสิทธิ์ของผู้ใช้ มีเพียงตัวช่วยเล็ก ๆ ที่ลบไฟล์ด้วยสิทธิ์ผู้ดูแลได้ ตัวช่วยสแกนไฟล์นั้นเองก่อนลบทุกครั้ง ไม่ตามลิงก์ และไม่ทำอย่างอื่น
- **ไฟล์ที่ตั้งใจทำให้แอปล่ม** ทำให้ข้ามได้แค่ไฟล์นั้น ตัวเฝ้าระวังยังทำงานต่อ และเราสุ่มสร้างไฟล์แบบนี้มาทดสอบทุกสัปดาห์
- **ตรวจอัตโนมัติ** หาช่องโหว่ในโค้ดและไลบรารีทุกครั้งที่แก้ และทุกสัปดาห์

## สิ่งที่ยังกันไม่ได้

- ตัวติดตั้งที่ดาวน์โหลดครั้งแรกยังไม่มีลายเซ็นนักพัฒนาของ Windows และ Apple ถ้าหน้าดาวน์โหลดถูกยึด คนที่ไม่ได้ตรวจหลักฐานจะไม่รู้
- คนที่ยึดบัญชี GitHub ได้อาจใช้กุญแจฐานข้อมูลส่งฐานข้อมูลผิด ๆ ทำให้แอปพลาดไวรัสหรือเตือนผิด แต่รันโค้ดในเครื่องคุณไม่ได้
- หน้าลงลายเซ็นมีสำเนาบนเว็บไซต์เพื่อให้ผู้ดูแลใช้จากมือถือได้ เว็บไซต์สร้างจาก GitHub ถ้าถูกยึดพร้อมกับที่ผู้ดูแลกำลังลงลายเซ็น กุญแจอาจถูกขโมยได้
- มัลแวร์ที่ทำงานในเครื่องด้วยสิทธิ์เดียวกับคุณแล้ว ปิดหรือแก้แอปนี้ได้
- โปรแกรมอื่นในเครื่องสั่งตัวช่วยให้ลบไฟล์ที่ฐานข้อมูลถือว่าอันตรายหรือน่าสงสัยได้โดยไม่ถามรหัสผ่าน แต่สั่งลบไฟล์อื่นไม่ได้ ยกเลิกสิทธิ์นี้ได้ในหน้าตั้งค่า
- ยังไม่มีผู้เชี่ยวชาญภายนอกตรวจโค้ด

---

# Security

## Reporting a vulnerability

Please use **[Report a vulnerability](https://github.com/erkawit/ingun-antivirus/security/advisories/new)**. Only the maintainers see it.
Do not describe it in an issue before a version that fixes it is out. Tell us the version, the system and the steps. If a file
trips the app, attach it in a ZIP file with a password. We answer as soon as we can, fix it in a new version, and then publish it
with credit to you if you like.

## How the app protects itself

All code is open. The protection does not lie in hiding it, but in private keys that are not in it.

- **New versions** need a signature (ECDSA P-256) by a key that is kept outside GitHub. Whoever takes over the GitHub account
  cannot send an update to the apps that are installed.
- **Threat definitions** need a signature by another key, which GitHub Actions uses. It cannot sign new versions.
- **No way back.** The apps refuse versions and definitions that are older than what they have seen.
- **Origin.** GitHub vouches for which code and workflow an installer was built from.
- **Administrator rights** belong to one small helper only. It deletes a file only after it scanned the file itself, follows no
  links and does nothing else. The app runs with the rights of the user.
- **Files that are made to crash the scanner** are passed over, and the guard goes on. We search for such files with made-up ones,
  at every change and for longer every week (`desktop/fuzz`).
- **Automatic checks** for holes in the code (CodeQL) and in libraries (cargo-audit, Dependabot), at every change and every week.
  The steps of the workflows are pinned to exact commits.

Check where an installer comes from, with the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify IngUn-Antivirus-Setup-x64.exe --repo erkawit/ingun-antivirus
```

## What this does not prevent

- The first download carries no developer signature of Windows or Apple yet. If the download page were taken over, only those who
  check the origin would notice.
- Whoever takes over the GitHub account could use the key for definitions. False definitions make the app miss threats or warn
  about harmless files. They cannot run code on your computer.
- The website has a copy of the signing page, so that the maintainer can use it from a phone. The website is built from GitHub. If it
  were taken over and the maintainer signed on it then, the key could be stolen. A copy that was saved before does not have this problem.
- Malware that already runs with your rights can stop or change the app.
- Any program on the computer can have the helper delete a file that the definitions call a threat or suspicious, without a
  password. It cannot have other files deleted. The settings take this right back.
- No outside expert has examined the code yet.

## For the maintainer: the two keys

`tools/sign.html` makes both keys and signs. Download it, open it in a browser, and use it offline if you like. It sends nothing.
On a phone, <https://ingun-antivirus.vercel.app/sign> is the same page.

1. Make the key for new versions. Keep the file and its password outside GitHub, in two places. **If it is lost, the installed apps
   can never be updated from inside again.** Its public key goes into `keys/release.txt`.
2. Make the key for definitions. The private key goes into the repository secret `INGUN_DEFINITIONS_KEY` and nowhere else. The public
   key goes into `keys/definitions.txt`.

If the key for definitions gets out, make a new one, replace the secret and the public key, and release a new version.
Never put a private key into a file of this repository, an issue or a chat.
