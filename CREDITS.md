# Credits

| What | Source | Licence |
|---|---|---|
| Barlow fonts (`assets/fonts/`) | Jeremy Tribby, https://github.com/jpt/barlow | SIL Open Font License 1.1 |
| Greek letters in the Barlow fonts | Open Sans Condensed, The Open Sans Project Authors (added by `tools/schrift_griechisch.py`) | SIL Open Font License 1.1 |
| Greek translation (`assets/texte/*.el.json`) | LampropoulosAntoine; the content texts in `assets/inhalt/pesm/core/texts/el` are machine-translated | MIT |
| Brazilian Portuguese translation (`assets/texte/*.pt.json`, `assets/inhalt/pesm/core/texts/pt`) | Eduardo Santiago (edusan6) | MIT |
| Interface sounds (`assets/sfx/`) | Kenney, https://kenney.nl | CC0 |
| Club positions and places (`assets/geo/`) | Wikidata (built with `tools/geo_bauen.py`) | CC0 |
| League rules 2025/26 (`daten/ligaregeln.toml`) | Wikipedia season articles, UEFA access list (sources listed in the file) | facts |
| Sample world (`assets/world.json`) | League and club structure of a Football Life world; **all player names are made up** | MIT |
| Rules, texts, stories, content pool (`assets/regeln`, `assets/texte`, `assets/story`, `assets/inhalt`) | Written for CalcioM (Python original, then called PES M), list in `assets/inhalt/QUELLEN.txt` | MIT |
| Club leadership, staff, stadiums and training grounds (`assets/vereinsfuehrung.toml`) | Wikipedia club articles (source URL per entry) | CC BY-SA 4.0 |
| Stadium photos, press outlet logos, reporter photos (loaded at runtime, not shipped) | Wikidata, Wikimedia Commons (credit line shown with each picture) | CC0, public domain, CC BY, CC BY-SA |
| Overall rating weights (`assets/ovr_weights_fl27.json`) | Own fit against FL27 ratings | MIT |
| Menu anthems (`assets/musik/`) | Composed for CalcioM, no recording or score used, not the music of any competition; sounds from the MuseScore_General SoundFont (S. Christian Collins, Frank Wen and others) | MIT |
| `vendor/miniquad`, `vendor/quad-snd` | miniquad and quad-snd by Fedor Logachev and contributors, lightly adapted (licence files in each folder) | MIT OR Apache-2.0 |

Not included: game files, Sider modules, crests, player photos, stadium pictures, kit textures and databases. CalcioM reads those at runtime from the player's own installation and never ships them.

Newspaper names, journalists and agents are invented. Club names are used only to name the clubs.

## BlankState222
Ideas for two FL27 sider modules come from BlankState222 (https://github.com/BlankState222): two-legged ties (`two_legs`) and start stamina (`start_stamina`). CalcioM does not copy their code; the match rules for first and second legs are written anew in `assets/fl27/livepatch/pesm-livepatch.lua`.

## SeetaFace face detection model
`assets/gesicht/seeta_fd_frontal_v1.0.bin` is the frontal face detection model of SeetaFace Detection (VIPL group, Institute of Computing Technology, Chinese Academy of Sciences), as shipped with the rustface crate. It is used to find the face in free player photos. BSD 2-Clause licence, see `assets/gesicht/LICENSE-seetaface`.
