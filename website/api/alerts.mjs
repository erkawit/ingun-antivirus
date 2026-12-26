// Latest entries of CISA's Known Exploited Vulnerabilities catalog (public domain, CC0), trimmed for the page.
// Vercel's edge keeps the answer for an hour and serves an older one for up to a day if CISA does not respond.
const SOURCES = [
  "https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json",
  "https://raw.githubusercontent.com/cisagov/kev-data/develop/known_exploited_vulnerabilities.json"
];
const KEEP = 150;

export const trim = d => ({
  updated: d.dateReleased,
  total: d.vulnerabilities.length,
  items: [...d.vulnerabilities].sort((a, b) => b.dateAdded.localeCompare(a.dateAdded)).slice(0, KEEP).map(v => ({
    id: v.cveID, vendor: v.vendorProject, product: v.product, name: v.vulnerabilityName,
    date: v.dateAdded, cwe: v.cwes?.[0] || "", ransom: v.knownRansomwareCampaignUse === "Known"
  }))
});

export default async function handler(req, res) {
  for (const url of SOURCES) {
    try {
      const r = await fetch(url, { signal: AbortSignal.timeout(4000) });
      if (!r.ok) continue;
      const body = trim(await r.json());
      res.setHeader("Cache-Control", "public, max-age=0, s-maxage=3600, stale-while-revalidate=86400, stale-if-error=86400");
      return res.status(200).json(body);
    } catch { /* try the next source */ }
  }
  res.setHeader("Cache-Control", "no-store");
  res.status(502).json({ error: "unavailable" });
}
