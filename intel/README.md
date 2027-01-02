# Where the threat definitions come from

`python3 intel/build.py defs` gathers them. GitHub Actions does it every six hours and publishes the files as the
release `definitions`, where the apps get them. `sign.py` signs their list, and the apps accept no other. No database server is needed.

| Source | Used for | Licence |
|---|---|---|
| [ESET malware-ioc](https://github.com/eset/malware-ioc) | hashes of malicious files, by family | BSD 2-Clause, © ESET spol. s r.o. |
| [malicious-hash](https://github.com/romainmarcoux/malicious-hash) | hashes from several public feeds | MIT, © Romain Marcoux |
| [TweetFeed](https://github.com/0xDanielLopez/TweetFeed) | hashes and sites that researchers posted | CC0 |
| [LOLDrivers](https://github.com/magicsword-io/LOLDrivers) | vulnerable and malicious Windows drivers | Apache 2.0 |
| [Stalkerware indicators](https://github.com/AssoEchap/stalkerware-indicators) | Android apps that spy on people | CC BY 4.0, Association Echap |
| [The Block List Project](https://github.com/blocklistproject/Lists) | phishing, scam, fraud and ransomware sites | Unlicense |
| [Destroylist](https://github.com/phishdestroy/destroylist) | phishing and scam sites | MIT |
| [Scam blocklist](https://github.com/durablenapkin/scamblocklist) | scam sites | MIT, © durablenapkin |
| [CrUX top lists](https://github.com/zakird/crux-top-lists) | popular sites, which are never listed | see the project |
| [CISA KEV](https://github.com/cisagov/kev-data) | vulnerabilities known to be exploited | public domain (CC0) |
| [CVE List](https://github.com/CVEProject/cvelistV5) | which versions have them | [CVE terms of use](https://www.cve.org/Legal/TermsOfUse) |
| `feeds.json` | headlines with links to their sources | belong to the sources |

## Which files count as malicious

A hash only counts as malicious when a careful source gives it (ESET or LOLDrivers, who look at each file) or when two sources
agree. All others are in parts of `malware.bin` of their own (`U256`, `USH1`, `UMD5`), as `unsure`. The apps up to 0.3.0 do not
read those parts. No app may ever take such a file away by itself.

`harmless.txt` lists harmless files that a source names by mistake, such as files of Windows that an attack made use of. They never
get in. `harmless.py` compares all sources with the more than two million files that [Winbindex](https://github.com/m417z/winbindex)
knows from Windows, and adds what it finds. Run it now and then, and before a release.

MalwareBazaar of abuse.ch can be added with the secret `ABUSE_CH_KEY`. Its terms ask for a paid subscription for commercial use,
so it is off without a key.

`web.json` holds the names that fake sites imitate, with the real sites. In the million most visited sites of CrUX it stops about
120 with normal protection, nearly all of them real imitations. Check that again after a change.

`phones.json` holds the phone numbers that scam gangs use: the marks +697 and +698 that Thai operators put in front of calls
from abroad, the countries where scam centres are, and the codes of satellite and premium services. It is the same file as
`data/phone-safety.json` of [IngUn Call](https://github.com/erkawit/IngUn-Call), with the sources of each entry, so change both.
The scanner asks about such a number in a page or a note (`Phone.*`); it never takes the file away.

`rules.txt` holds the project's own rules for scripts, web shells, documents and shortcuts. `apps.json` says how programs are
recognised on each system, and `ends.json` when each Windows build stops getting patches.

## Reporting a mistake

Add the hash of a harmless file to `harmless.txt`, after a comparison with the original. For a mistake of `rules.txt`, open an issue with
the name that the app showed.
