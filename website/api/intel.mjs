// What the knowledge base shows besides vulnerabilities:
//   definitions, news: files that the workflow "Definitions" of this project publishes for the apps (null until it has run)
//   findings: how often researchers reported each kind of threat lately, counted from TweetFeed (CC0). Only counts are
//             passed on, never the dangerous addresses themselves.
import { first, send } from "./_lib.mjs";

const OURS = "https://github.com/erkawit/ingun-antivirus/releases/download/definitions/";
const TWEETS = ["https://api.tweetfeed.live/v1/month", "https://raw.githubusercontent.com/0xDanielLopez/TweetFeed/master/month.csv"];

/** One report: its time, and its tags in small letters. */
export function reports(text) {
  if (/^\s*[[{]/.test(text)) {
    const all = JSON.parse(text);
    return (Array.isArray(all) ? all : all.data || []).map(r => ({ date: String(r.date || ""), tags: Array.isArray(r.tags) ? r.tags.map(String) : String(r.tags || "").split(/[\s,]+/) }));
  }
  return text.split("\n").filter(Boolean).map(line => { const c = line.split(","); return { date: c[0], tags: (c[4] || "").split(" ") } });
}

export function count(all) {
  const found = new Map();
  let since = "", until = "";
  for (const { date, tags } of all) {
    if (!/^\d{4}-\d\d-\d\d/.test(date)) continue;
    if (!since || date < since) since = date;
    if (date > until) until = date;
    for (const tag of new Set(tags.map(t => t.toLowerCase().replace(/^#/, "")))) {
      if (!/^[a-z0-9_]{2,30}$/.test(tag)) continue;
      const f = found.get(tag) || { tag, reports: 0, last: "" };
      f.reports++;
      if (date > f.last) f.last = date;
      found.set(tag, f);
    }
  }
  if (!until) throw new Error("no reports");
  return { since: since.slice(0, 10), updated: until, tags: [...found.values()].sort((a, b) => b.reports - a.reports).slice(0, 60).map(f => ({ ...f, last: f.last.slice(0, 10) })) };
}

export default async function handler(req, res) {
  const [definitions, news, findings] = await Promise.all([
    first([OURS + "definitions.json"], async r => { const { version, time, counts } = await r.json(); return { version, time, counts } }),
    first([OURS + "news.json"], async r => (await r.json()).filter(n => /^https:\/\//.test(n.url)).slice(0, 80).map(({ title, url, source, lang, time }) => ({ title, url, source, lang, time }))),
    first(TWEETS, async r => count(reports(await r.text())), 8000)
  ]);
  send(res, definitions || news || findings ? { definitions, news, findings } : null, 10800);
}
