// Draws the three books of this site: the guide, the knowledge base and the source page. Each brings its own window.BOOK:
//   id, title, search, start: [chapter, label], devices, ticks, SHOTS, TITLES, GROUPS, PAGES, JOBS, widgets, more
{
const $ = id => document.getElementById(id), root = document.documentElement, B = window.BOOK;
const store = (k, v) => { try { if (v === undefined) return localStorage[k]; localStorage[k] = v } catch {} };
const { GROUPS, PAGES } = B;
const BOOKS = [["manual", "คู่มือ", "Guide"], ["library", "คลังความรู้", "Knowledge"], ["source", "ซอร์สโค้ด", "Source"]];
const DEVICES = [["windows", "Windows"], ["mac", "Mac"], ["linux", "Linux"], ["android", "Android"]];
const REPO = "https://github.com/erkawit/ingun-antivirus";
let lang = store("lang") || (/^th/i.test(navigator.language) ? "th" : "en");
let device = store("manualDevice"); if (!DEVICES.some(d => d[0] === device)) device = /Android/i.test(navigator.userAgent) ? "android" : /Mac/i.test(navigator.userAgent) ? "mac" : /Linux/i.test(navigator.userAgent) ? "linux" : "windows";
const read = new Set((store("manualRead") || "").split(",").filter(id => B.ticks && PAGES.slice(1).some(p => p.id === id)));
let page = PAGES[0];
const total = () => PAGES.length - 1; // the welcome page is not a chapter
const L = (th, en) => lang === "th" ? th : en, T = p => p[lang === "th" ? "th" : "en"];
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e };
const button = (cls, text, f) => { const b = el("button", cls, text); b.type = "button"; b.onclick = f; return b };

/* The mascot, redrawn from the logo so its face can change. */
const EYES = {
  open: `<g class="lid" stroke="none"><ellipse cx="511" cy="546" rx="30" ry="40" fill="#0a0f2c"/><ellipse cx="739" cy="546" rx="30" ry="40" fill="#0a0f2c"/><circle cx="521" cy="530" r="9" fill="#fff"/><circle cx="749" cy="530" r="9" fill="#fff"/></g>`,
  happy: `<path d="M476 560q35-48 70 0M704 560q35-48 70 0"/>`,
  wink: `<ellipse cx="511" cy="546" rx="30" ry="40" fill="#0a0f2c" stroke="none"/><path d="M704 552q35-34 70 0"/>`,
  sleep: `<path d="M476 540q35 38 70 0M704 540q35 38 70 0"/>`,
  look: `<circle cx="511" cy="546" r="46" fill="#fff" stroke-width="14"/><circle cx="739" cy="546" r="46" fill="#fff" stroke-width="14"/><circle cx="528" cy="550" r="22" fill="#0a0f2c" stroke="none"/><circle cx="756" cy="550" r="22" fill="#0a0f2c" stroke="none"/>`
};
EYES.wow = EYES.open;
const SHIELD = `<svg class="cat" viewBox="250 160 752 806" aria-hidden="true"><path fill="#0a0f2c" stroke="light-dark(#0a0f2c,#eceefa)" stroke-width="8" d="M262 270Q262 172 360 172H430Q478 172 502 210L540 268H712L750 210Q774 172 822 172H892Q990 172 990 270V650Q990 740 900 815 800 900 660 950 626 962 592 950 450 900 352 815 262 740 262 650Z"/><path fill="#ff8f70" d="M292 360V275Q292 202 362 202H432Q462 202 478 226L522 290H380Q328 290 328 348 305 350 292 360Z"/><path fill="#ff1228" d="M960 360V275Q960 202 890 202H820Q790 202 774 226L730 290H872Q924 290 924 348 947 350 960 360Z"/><path fill="#fff" d="M352 348V345Q352 307 390 307H862Q900 307 900 345V348Z"/><path stroke="#1fc27a" stroke-width="16" stroke-linecap="round" d="M400 330H720"/><path fill="#d1062f" d="M286 420Q286 370 336 370H916Q966 370 966 420V650Q966 725 885 795 790 875 650 926 626 935 602 926 462 875 367 795 286 725 286 650Z"/>`;
const cat = (mood = "open") => `${SHIELD}<path fill="#fff" d="M383 565Q383 480 435 430 475 400 515 430L560 463Q566 467 575 467H677Q686 467 692 463L737 430Q777 400 817 430 867 480 867 565 867 708 626 708 383 708 383 565Z"/><g fill="none" stroke="#0a0f2c" stroke-width="22" stroke-linecap="round" stroke-linejoin="round">${EYES[mood] || EYES.open}${mood === "wow" ? `<ellipse cx="626" cy="648" rx="22" ry="26" fill="#0a0f2c" stroke="none"/>` : `<path d="M553 605Q555 630 588 630 626 630 626 598 626 630 664 630 697 630 699 605"/>`}</g><path fill="#0a0f2c" d="M601 575Q601 564 615 564H637Q651 564 651 575 651 588 626 606 601 588 601 575Z"/><path fill="none" stroke="#fff" stroke-width="18" stroke-linecap="round" stroke-linejoin="round" d="M488 772V742H522M730 742H764V772M488 830V860H522M730 860H764V830"/><path fill="none" stroke="#4be38c" stroke-width="42" stroke-linecap="round" stroke-linejoin="round" d="M566 800 610 842 688 764"/></svg>`;
/* The same shield with a job on its front instead of a face. */
const badge = id => `${SHIELD}<g fill="none" stroke="#fff" stroke-width="42" stroke-linecap="round" stroke-linejoin="round">${B.JOBS[id] || ""}</g></svg>`;

/* {{Scan}} is a button in the app. <a href="gh:path"> opens that file at the commit the text describes. */
const inline = s => s.replace(/\{\{(.+?)\}\}/g, `<b class="ui">$1</b>`);
const plain = s => { const d = new DOMParser().parseFromString(inline(s), "text/html"); if (B.devices) d.querySelectorAll("[data-p]").forEach(e => { if (!e.dataset.p.includes(device)) e.remove() }); return d.body };
const links = box => box.querySelectorAll("a[href]").forEach(a => {
  const h = a.getAttribute("href");
  if (h.startsWith("gh:")) a.href = `${REPO}/${/\.\w+$/.test(h) ? "blob" : "tree"}/${B.commit}/${h.slice(3)}`;
  if (/^https:/.test(a.href) && a.host !== location.host) { a.target = "_blank"; a.rel = "noopener" }
});

const picture = f => {
  const n = f.dataset.shot, fr = el("div", "fr"), phone = f.dataset.p === "android"; if (phone) f.classList.add("ph");
  ["light", "dark"].forEach(t => { const m = new Image(...(phone ? [648, 1405] : n === "setup" ? [1380, 870] : [1300, 875])); m.className = t === "light" ? "lt" : "dk"; m.loading = "lazy"; m.alt = f.dataset.alt; m.src = `/img/manual/${phone ? "android/" : ""}${n}-${lang}-${t}.webp`; fr.append(m) });
  f.prepend(fr); f.append(el("figcaption", "", f.dataset.alt)); return fr;
};
const pins = (box, shot, alt, spots) => {
  const f = el("figure", "pic"); f.dataset.shot = shot; f.dataset.alt = alt; box.className = ""; box.append(f);
  const fr = picture(f), list = el("ol", "spots"), all = [];
  const pick = n => all.forEach(([a, b], i) => [a, b].forEach(x => x.setAttribute("aria-pressed", i === n)));
  spots.forEach(([x, y, th, en, th2, en2], i) => {
    const p = button("pin", i + 1, () => pick(i)); p.style.left = x + "%"; p.style.top = y + "%"; p.setAttribute("aria-label", L(th, en)); fr.append(p);
    const b = button("", undefined, () => pick(i)), t = el("span"); b.append(el("i", "", i + 1), t); t.append(el("b", "", L(th, en)), el("span", "", L(th2, en2)));
    const li = el("li"); li.append(b); list.append(li); all.push([p, b]);
  });
  box.append(list); pick(0);
};

/* What a widget gets to work with. */
const kit = { $, el, button, pins, cat, badge, inline, links, L, lang: () => lang, device: () => device, redraw: except => { if (page.id === except) return drawNav(), find(); const y = scrollY; render(false); scrollTo(0, y); find() } };

const drawNav = () => {
  $("nav").replaceChildren(...GROUPS.flatMap(g => [el("h2", "", L(g.th, g.en)), ...PAGES.filter(p => p.g === g.id).flatMap(p => {
    const n = PAGES.indexOf(p), a = el("a"), done = read.has(p.id), t = el("span", "tick" + (done ? " y" : ""), done ? "" : n || ""); a.href = "#" + p.id; if (!n) t.innerHTML = cat("happy");
    if (done) { t.setAttribute("role", "img"); t.setAttribute("aria-label", L("อ่านแล้ว", "Read")) }
    a.append(t, el("span", "", T(p).t)); if (p !== page) return a; a.setAttribute("aria-current", "page");
    return [a, ...(n ? [...$("page").querySelectorAll("h2")].map((h, i) => { const x = el("a", "sub", `${n}.${i + 1} ${h.textContent}`); x.href = "#" + h.id; return x }) : [])];
  })]));
  $("score").hidden = !B.ticks; if (!B.ticks) return;
  const n = read.size, all = total(), d = el("div"), b = el("div", "bar"), i = el("i"); i.style.width = n / all * 100 + "%"; b.append(i);
  d.append(el("span", "", n === all ? L("อ่านครบทุกบทแล้ว เก่งมาก", "Every page read. Well done!") : L(`อ่านแล้ว ${n} จาก ${all} บท`, `${n} of ${all} pages read`)), b); $("score").innerHTML = cat(n === all ? "happy" : n ? "open" : "sleep"); $("score").append(d);
};
const done = id => { if (!B.ticks || read.has(id) || id === PAGES[0].id) return; read.add(id); store("manualRead", [...read].join(",")); drawNav(); party() };
const party = () => { if (!B.ticks || read.size < total() || $("page").querySelector(".party")) return; const b = el("div", "party"); b.innerHTML = cat("happy"); b.append(el("b", "", L("อ่านครบทุกบทแล้ว", "You have read every page")), el("p", "", L("ตอนนี้คุณรู้จักแอพดีพอที่จะสอนคนข้าง ๆ ได้แล้ว", "You now know the app well enough to teach someone else."))); $("page").querySelector(".next").before(b) };

let watch;
const render = (scroll = true) => {
  const [id, part] = decodeURIComponent(location.hash.slice(1)).split("/"); page = PAGES.find(p => p.id === id) || PAGES[0];
  const p = T(page), at = PAGES.indexOf(page), main = $("page"), body = el("div"), home = at === 0, title = L(...B.title);
  root.lang = lang; document.title = (home ? "" : p.t + " | ") + title;
  const h = el("div", home ? "hello" : "top"), t = el("div"); h.innerHTML = cat(home ? "happy" : page.mood); h.prepend(t);
  if (!home) t.append(el("p", "crumb", L(GROUPS.find(g => g.id === page.g).th, GROUPS.find(g => g.id === page.g).en)));
  t.append(el("h1", "", (home ? p.h : p.t).replace(/ช่องโหว่/g, "ช่อง\u2060โหว่")), el("p", "sum", p.s));
  if (home) { const go = el("a", "btn", L(B.start[1], B.start[2])); go.href = "#" + B.start[0]; t.append(go) }
  body.append(h);
  if (B.devices) {
    const dev = el("div", "dev"); dev.setAttribute("role", "group"); dev.setAttribute("aria-label", L("อุปกรณ์ของคุณ", "Your device")); if (home) dev.style.marginTop = "24px";
    DEVICES.forEach(([k, n]) => { const b = button("", n, () => { device = k; store("manualDevice", k); const y = scrollY; render(false); scrollTo(0, y); $("page").querySelector('.dev [aria-pressed="true"]').focus({ preventScroll: true }) }); b.setAttribute("aria-pressed", k === device); dev.append(b) }); body.append(dev);
  }
  body.append(...plain(p.b).childNodes);
  body.querySelectorAll("h2").forEach((h, i) => h.id = page.id + "/" + (i + 1));
  body.querySelectorAll(".tip,.warn").forEach(t => { const d = el("div"); d.append(...t.childNodes); t.innerHTML = cat(t.dataset.mood || (t.className === "tip" ? "wink" : "wow")); t.append(d) });
  body.querySelectorAll("[data-shot]").forEach(picture);
  body.querySelectorAll("[data-cards]").forEach(c => { c.className = "cards"; c.dataset.cards.split(" ").forEach((id, i) => { const q = PAGES.find(x => x.id === id); if (!q) return; const a = el("a"), s = el("span"); a.href = "#" + id; a.style.setProperty("--k", ["var(--rose)", "var(--green)", "var(--wash)"][i % 3]); a.innerHTML = badge(id); s.append(el("b", "", T(q).t), el("small", "", T(q).s)); a.append(s); c.append(a) }) });
  body.querySelectorAll("[data-demo]").forEach(b => { const k = b.dataset.demo; let out; b.className = "demo"; const h = el("div", "h"); h.innerHTML = cat("wink"); h.append(el("span", "", L(...B.TITLES[k]))); b.append(h); out = el("p", "say"); out.setAttribute("aria-live", "polite"); B.widgets[k](b, kit, s => out.textContent = s); b.append(out) });
  body.querySelectorAll("[data-w]").forEach(b => B.widgets[b.dataset.w](b, kit));
  body.querySelectorAll(".pic img").forEach(m => { if (m.closest("[data-w]")) return; const a = el("a", m.className); a.href = m.src; a.target = "_blank"; a.rel = "noopener"; a.setAttribute("aria-label", L("เปิดภาพขนาดเต็ม: ", "Open full-size picture: ") + m.alt); m.className = ""; m.replaceWith(a); a.append(m) });
  links(body);
  const nx = el("div", "next"); [[at - 1, L("ก่อนหน้า", "Previous")], [at + 1, L("บทต่อไป", "Next")]].forEach(([i, l]) => { const q = PAGES[i] || (i > 0 && PAGES[0]); if (!q) return; const a = el("a"); a.href = "#" + q.id; a.append(el("small", "", PAGES[i] ? l : L("จบแล้ว", "The end")), document.createTextNode(PAGES[i] ? T(q).t : L("กลับหน้าแรก", "Back to the first page"))); nx.append(a) }); body.append(nx);
  main.replaceChildren(...body.childNodes);
  $("skip").textContent = L("ข้ามไปเนื้อหา", "Skip to content"); $("get").textContent = L("หน้าดาวน์โหลด", "Download page");
  $("books").setAttribute("aria-label", "IngUn Antivirus"); $("books").replaceChildren(...BOOKS.map(([k, th, en]) => { const a = el("a", "", L(th, en)); a.href = "/" + k; if (k === B.id) a.setAttribute("aria-current", "page"); return a }));
  $("lang").textContent = L("English", "ไทย"); $("lang").lang = L("en", "th"); $("q").placeholder = L(...B.search); $("q").setAttribute("aria-label", $("q").placeholder); $("menu").textContent = L("สารบัญ", "Contents");
  themeButton(); drawNav(); party();
  watch?.disconnect(); if (B.ticks) { watch = new IntersectionObserver(e => { if (e.some(x => x.isIntersecting)) done(page.id) }); watch.observe(nx) }
  if (scroll) { const h = part && document.getElementById(page.id + "/" + part); h ? h.scrollIntoView() : scrollTo(0, 0) }
};
const open = v => { $("side").classList.toggle("open", v); $("menu").setAttribute("aria-expanded", v) };
$("skip").onclick = e => { e.preventDefault(); $("page").focus() };
$("menu").onclick = () => { $("q").value = ""; find(); open(!$("side").classList.contains("open")) };
const find = () => {
  const q = $("q").value.trim().toLowerCase(); $("nav").hidden = !!q; $("score").hidden = !!q || !B.ticks; $("hits").hidden = !q; if (!q) return;
  const words = q.split(/\s+/), out = [];
  PAGES.forEach(p => {
    const parts = [[p.id, T(p).t, T(p).t + " " + T(p).s + " "]]; let n = 0;
    for (const e of plain(T(p).b).children) {
      if (e.tagName === "H2") parts.push([p.id + "/" + ++n, T(p).t + ": " + e.textContent, e.textContent + " "]);
      else { const all = [...e.querySelectorAll("li,summary,p,td")]; parts.at(-1)[2] += (all.length ? all.map(x => x.textContent).join(" ") : e.textContent) + " " }
    }
    parts.forEach(([id, t, s]) => { const low = (t + " " + s).toLowerCase(); if (words.every(w => low.includes(w))) out.push([words.every(w => t.toLowerCase().includes(w)) ? 0 : 1, id, t, s.replace(/\s+/g, " ")]) });
  });
  out.sort((a, b) => a[0] - b[0]);
  const hits = out.slice(0, 12).map(([, id, t, s]) => {
    const a = el("a"), m = el("small"), i = Math.max(0, s.toLowerCase().indexOf(words[0])), from = Math.max(0, i - 24); a.href = "#" + id; a.append(el("b", "", t));
    if (s.toLowerCase().includes(words[0])) m.append((from ? "…" : "") + s.slice(from, i).replace(/^[\u0e31\u0e33-\u0e3a\u0e47-\u0e4e]+/, ""), el("mark", "", s.slice(i, i + words[0].length)), s.slice(i + words[0].length, i + 60) + "…"); a.append(m); return a;
  });
  (B.more?.(words, kit) || []).forEach(([href, t, s], i) => { const a = el("a"); a.href = href; a.append(el("b", "", t), el("small", "", s)); hits.splice(i, 0, a) });
  $("hits").replaceChildren(...hits);
  if (!hits.length) { const d = el("div", "none"); d.innerHTML = cat("look"); d.append(el("p", "", L("ไม่เจอคำนี้ ลองใช้คำที่สั้นลง", "Nothing found. Try a shorter word."))); $("hits").append(d) }
};
$("q").oninput = () => { find(); open(!!$("q").value.trim()) };
$("side").addEventListener("click", e => { if (e.target.closest("a")) { open(false); $("q").value = ""; find() } });
addEventListener("keydown", e => { if (e.key === "Escape") open(false); if (e.key === "/" && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); $("q").focus() } });
const dark = () => root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme:dark)").matches;
const themeButton = () => { $("theme").innerHTML = dark() ? '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600 7 7M17 17l1.400 1.400M5.600 18.400 7 17M17 7l1.400-1.400"/></svg>' : '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z"/></svg>'; $("theme").setAttribute("aria-label", dark() ? L("ใช้โทนสว่าง", "Use the light theme") : L("ใช้โทนมืด", "Use the dark theme")) };
$("theme").onclick = () => { root.dataset.theme = dark() ? "light" : "dark"; store("theme", root.dataset.theme); themeButton() };
matchMedia("(prefers-color-scheme:dark)").addEventListener("change", themeButton);
$("lang").onclick = () => { lang = L("en", "th"); store("lang", lang); find(); render(false) };
addEventListener("hashchange", () => { render(); $("page").focus({ preventScroll: true }) });
render();
B.ready?.(kit);
}
