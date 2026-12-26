# IngUn Antivirus website

Static pages plus a few Vercel functions. No build step and no dependencies.

| File | What it does |
|---|---|
| `index.html`, `style.css`, `app.js` | The page. Thai text is in the HTML, English in `app.js` |
| `release.js` | Download links. Each system shows "in development" until its `url` is set |
| `threats.js` | The nine kinds of threats and what each weakness means, for the front page and the knowledge base |
| `manual.html`, `library.html`, `source.html` | The guide, the knowledge base and the page on checking the source. All three are drawn by `book.js` with `book.css` |
| `manual-text.js`, `library-text.js`, `source-text.js` | Their chapters, in Thai and English |
| `library-live.js` | The parts of the knowledge base that come from the functions below |
| `img/manual/` | The app's own interface in both languages and themes: Windows and Mac with sample data, Android from a test phone |
| `api/alerts.mjs` | Latest entries from CISA's Known Exploited Vulnerabilities catalog, cached for an hour |
| `api/holes.mjs` | All entries of that catalog, cached for an hour |
| `api/intel.mjs` | Counts of recent malware reports from TweetFeed, and the definitions and news that the workflow "Definitions" publishes, cached for three hours |

`source-text.js` and `manual-text.js` describe the app at the commit named in `commit`. When the app changes, read the code again, correct
the texts and move the commit. The knowledge base shows news and the size of the app's definitions once the release `definitions` exists.

The section `#plan` lists goals for the first version. Reword an item when that part of the app works.

On Vercel, set the project's root directory to `website`. Run it locally with `vercel dev`.
Fonts: Anuphan, SIL Open Font License (`fonts/OFL.txt`).
