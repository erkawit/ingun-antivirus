# IngUn Antivirus website

Static page plus one Vercel function. No build step and no dependencies.

| File | What it does |
|---|---|
| `index.html`, `style.css`, `app.js` | The page. Thai text is in the HTML, English in `app.js` |
| `release.js` | Download links. Each system shows "in development" until its `url` is set |
| `api/alerts.mjs` | Latest entries from CISA's Known Exploited Vulnerabilities catalog, cached for an hour |

The section `#plan` lists goals for the first version. Reword an item when that part of the app works.

On Vercel, set the project's root directory to `website`. Run it locally with `vercel dev`.
Fonts: Anuphan, SIL Open Font License (`fonts/OFL.txt`).
