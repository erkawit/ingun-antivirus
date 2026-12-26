// The whole catalog of vulnerabilities known to be exploited, for the search in the knowledge base.
// Each entry: [CVE, vendor, product, name, date added, CWE, 1 if ransomware uses it]
import { CISA, first, send } from "./_lib.mjs";

export const pack = d => ({
  updated: d.dateReleased,
  items: [...d.vulnerabilities].sort((a, b) => b.dateAdded.localeCompare(a.dateAdded)).map(v => [
    v.cveID, v.vendorProject, v.product, v.vulnerabilityName, v.dateAdded, v.cwes?.[0] || "", v.knownRansomwareCampaignUse === "Known" ? 1 : 0
  ])
});

export default async function handler(req, res) {
  send(res, await first(CISA, async r => pack(await r.json())), 3600);
}
