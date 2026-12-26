// The latest entries of CISA's Known Exploited Vulnerabilities catalog (public domain, CC0), for the front page.
import { CISA, first, send } from "./_lib.mjs";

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
  send(res, await first(CISA, async r => trim(await r.json())), 3600);
}
