// Shared by the functions in this folder. Files that start with "_" get no address of their own.
export const CISA = [
  "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json",
  "https://raw.githubusercontent.com/cisagov/kev-data/develop/known_exploited_vulnerabilities.json"
];

/** The first of some addresses that gives something `read` can use, or null. */
export async function first(urls, read, wait = 5000) {
  for (const url of urls) {
    try {
      const r = await fetch(url, { signal: AbortSignal.timeout(wait), headers: { "User-Agent": "IngUn-Antivirus-Website" } });
      if (r.ok) return await read(r, url);
    } catch { /* try the next one */ }
  }
  return null;
}

/** Vercel's edge keeps an answer for `seconds` and may serve an older one for a day while it gets a new one. */
export function send(res, body, seconds) {
  if (!body) {
    res.setHeader("Cache-Control", "no-store");
    return res.status(502).json({ error: "unavailable" });
  }
  res.setHeader("Cache-Control", `public, max-age=0, s-maxage=${seconds}, stale-while-revalidate=86400, stale-if-error=86400`);
  return res.status(200).json(body);
}
