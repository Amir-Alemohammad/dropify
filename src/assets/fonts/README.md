# Bundled fonts

All files are SIL OFL 1.1 (license texts alongside). Loaded only from these local files; the app never requests a remote font (P3).

| Family | File | Source | Size |
| --- | --- | --- | --- |
| Vazirmatn (400-700 used) | `Vazirmatn-Variable.woff2` | rastikerdar/vazirmatn release v33.003, `fonts/webfonts/Vazirmatn[wght].woff2` | 111152 B |
| Bricolage Grotesque 500 | `BricolageGrotesque-Medium.woff2` | ateliertriay/bricolage commit 84745e5b96261ae5f8c6c856e262fe78d1d6efdd, `fonts/ttf/BricolageGrotesque-Medium.ttf` | 46940 B |
| Bricolage Grotesque 700 | `BricolageGrotesque-Bold.woff2` | same commit, `BricolageGrotesque-Bold.ttf` | 47044 B |
| JetBrains Mono 400 | `JetBrainsMono-Regular.woff2` | JetBrains/JetBrainsMono release v2.304, `fonts/webfonts/JetBrainsMono-Regular.woff2` | 92164 B |

Total: 297300 B.

- Vazirmatn: one variable file (111152 B) instead of four static weights 400/500/600/700 (203 KB together); the variable file is smaller and covers every weight.
- Bricolage Grotesque ships no WOFF2 (the repo has no release), so the two static TTFs were converted: `uvx --from 'fonttools[woff]' fonttools ttLib.woff2 compress <file>.ttf`.
- The license files are the upstream `OFL.txt` of each project.
