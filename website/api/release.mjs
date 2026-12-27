// The latest published version, as the script that sets window.RELEASE. It comes from update.json of the release, so the
// download links change with each release and the site does not have to be deployed again.
const OURS = "https://github.com/erkawit/ingun-antivirus/releases/";
const SYSTEMS = {
  windows: ["windows", "IngUn-Antivirus-Setup-x64.exe", "Windows 10 1809+ (64-bit)"],
  mac: ["macos", "IngUn-Antivirus-macOS-universal.dmg", "macOS 12+"],
  android: ["android", "IngUn-Antivirus-Android.apk", "Android 8+"]
};
const LINUX = { deb: "deb", rpm: "rpm", tar: "tar.gz" };

/** What the page needs. `about` is update.json, null when nothing is published, or undefined when GitHub did not answer. */
export function release(about) {
  const version = /^\d+\.\d+\.\d+$/.test(about?.version) ? about.version : "";
  const out = { version };
  const find = (kind, name) => {
    const file = version && about.files?.[kind]?.name === name ? about.files[kind] : null;
    if (file) return { url: `${OURS}download/v${version}/${name}`, size: file.size > 0 ? `${(file.size / 1048576).toFixed(1)} MB` : "" };
    // These addresses always lead to the newest version, so they do when its details are missing.
    return about === undefined ? { url: `${OURS}latest/download/${name}`, size: "" } : { url: "", size: "" };
  };
  for (const [key, [kind, name, requires]] of Object.entries(SYSTEMS)) {
    const file = find(kind, name);
    out[key] = { ...file, requires: file.url && requires };
  }
  // Linux has a file for each kind of package and processor.
  out.linux = Object.entries(LINUX).flatMap(([kind, end]) => ["x64", "arm64"].map(arch => ({ kind, arch, ...find(`linux-${kind}-${arch}`, `IngUn-Antivirus-Linux-${arch}.${end}`) }))).filter(f => f.url);
  return out;
}

export default async function handler(req, res) {
  let about;
  try {
    const r = await fetch(OURS + "latest/download/update.json", { signal: AbortSignal.timeout(4000), headers: { "User-Agent": "IngUn-Antivirus-Website" } });
    about = r.ok ? await r.json() : r.status === 404 ? null : undefined;
  } catch { /* GitHub did not answer */ }
  res.setHeader("Content-Type", "text/javascript; charset=utf-8");
  res.setHeader("Cache-Control", `public, max-age=0, s-maxage=${about ? 600 : 60}, stale-while-revalidate=86400`);
  return res.status(200).send(`window.RELEASE = ${JSON.stringify(release(about))};\n`);
}
