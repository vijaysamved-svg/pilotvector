# Asset attribution

## Indic hyphenation patterns

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `crates/text/patterns/hyph-hi.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-hi.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-mr.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-mr.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-gu.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-gu.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-bn.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-bn.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-pa.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-pa.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-ta.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-ta.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-te.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-te.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-kn.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-kn.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-ml.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-ml.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-or.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-or.tex | MIT (selected option) | Unmodified; full license in file |
| `crates/text/patterns/hyph-as.tex` | Santhosh Thottingal | https://github.com/hyphenation/tex-hyphen/blob/5684c0f51c0b81133db2efbe60a408b4155a3ff5/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-as.tex | MIT (selected option) | Unmodified; full license in file |

## Printing-condition characterization data

Fogra's terms (https://fogra.org/en/downloads/work-tools/characterisation-data): "Free use and redistribution of the Fogra characterisation data is permitted, including redistribution as part of commercial and non-commercial software, provided that the data are distributed unmodified and Fogra is identified as the source. The designation FOGRAxx may be used solely to identify the respective reference data. Such use does not imply certification, approval or endorsement by Fogra." PilotVector computes its Coated CMYK (FOGRA51) and Uncoated CMYK (FOGRA52) working spaces from these files at run time; the files themselves are not changed.

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `crates/color/data/FOGRA51.txt` | Fogra Forschungsgesellschaft Druck e.V. (www.fogra.org) | https://fogra.org/fileadmin/files/7_downloads/Charakterisierungsdaten/F51-52.zip | Fogra characterization data terms (above): redistribution of the unmodified data with Fogra named as the source | Unmodified, byte for byte (SHA-256 `ad472a1c0bdafd558597ff93eeda5175805086565af814cb6346e910e2f25aa5`, checked by a test) |
| `crates/color/data/FOGRA52.txt` | Fogra Forschungsgesellschaft Druck e.V. (www.fogra.org) | https://fogra.org/fileadmin/files/7_downloads/Charakterisierungsdaten/F51-52.zip | Fogra characterization data terms (above): redistribution of the unmodified data with Fogra named as the source | Unmodified, byte for byte (SHA-256 `be4f0732328ed62ade63ec7f317d3b9e9dad6bbe2430fefddaf0f901d5ba13d6`, checked by a test) |

Every non-code asset in this repository (icons, images, fonts, example art, colour profiles, presets) is listed here with its author, source and licence. `cargo xtask assets` (part of `cargo xtask ci`) fails if an asset file is missing from this table.

**Policy (mandatory):** PilotVector contains **no Adobe iconography, images, artwork, presets, swatch/brush/symbol/pattern libraries or ICC profiles**. Every asset is either original work by PilotVector contributors, or third-party material under an open licence (OSI open source, public domain / CC0, or Creative Commons that allows redistribution), and it is attributed below. Screenshots of Adobe software are never committed. The one exception is the DeskPilot name, wordmark and logos in `docs/brand/`: DeskPilot trademarks, not open source, usable only under [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).

Generated-in-code art is original and has no file to list. This covers the default swatches, brushes, symbols, patterns, graphic styles, image-trace presets and the Learn panel's practice samples (`crates/ui-egui/src/panels/learn/samples.rs`).

**Font files are never committed here.** Fonts shared by the DeskPilot apps live in [storytold/craft-fonts](https://github.com/storytold/craft-fonts). The small Latin UI/document fonts below predate that rule and stay.

**Optional build input: craft-fonts.** Builds made with `CRAFT_FONTS_DIR=<craft-fonts checkout>` (all official releases) embed the Japanese fonts listed in its [`ATTRIBUTION.md`](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md): BIZ UDPGothic Regular and Bold, Shippori Mincho Regular and BIZ UDMincho Regular (web builds: BIZ UDPGothic Regular only), all under the SIL Open Font License 1.1. They are not files in this repository; release packages carry each one's `OFL-<family>.txt`. Builds without `CRAFT_FONTS_DIR` embed none of them. Desktop builds with a checkout whose opt-in `fonts/latin-manifest.txt` lists Noto Sans Condensed SemiBold (The Noto Project Authors, SIL Open Font License 1.1, from the [notofonts/latin-greek-cyrillic NotoSans-v2.015 release](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015)) also embed that face, for document tab titles.

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `epaint_default_fonts/fonts/egui-icons.ttf` (egui dependency) | John Slegers (emoji-icon-font) | https://github.com/storytold/egui/blob/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts/egui-icons.txt; original https://github.com/jslegers/emoji-icon-font | MIT (full text in NOTICE) | Small special-icon subset embedded by default_fonts |
| `epaint_default_fonts/fonts/emoji-icon-font.ttf` (egui dependency) | John Slegers | https://github.com/storytold/egui/blob/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt; original https://github.com/jslegers/emoji-icon-font | MIT (full text in NOTICE) | Parent face embedded by monochrome_emoji_fonts |
| `docs/brand/deskpilot-logo-white.png` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-logo-white.svg` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-logo.png` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-logo.svg` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-mark-black.png` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-mark-black.svg` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-mark.png` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `docs/brand/deskpilot-mark.svg` | upstream authors (project owner) | https://github.com/storytold | DeskPilot trademark, see docs/brand/LICENSE-brand.txt (not open source) | Used in README only; not shipped in the app |
| `assets/app-icon/LICENSE.txt` | (licence/readme text) | PilotVector | MIT OR Apache-2.0 |  |
| `assets/app-icon/README.md` | (licence/readme text) | PilotVector | MIT OR Apache-2.0 |  |
| `assets/app-icon/hicolor/128x128/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/16x16/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/24x24/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/256x256/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/32x32/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/48x48/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/512x512/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/64x64/apps/com.deskpilot.pilotvector.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/hicolor/scalable/apps/com.deskpilot.pilotvector.svg` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector-1024.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector-macos-512.png` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector-nightly-1024.png` | Project owner (upstream authors) | Recoloured from the stable app tile by `packaging/nightly-icons.py`, original artwork drawn in DeskPilot for PilotVector | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | Nightly `.app` master: the full tile with Apple's margin, 1024 px |
| `assets/app-icon/pilotvector-nightly.icns` | Project owner (upstream authors) | Recoloured from the stable app tile by `packaging/nightly-icons.py`, original artwork drawn in DeskPilot for PilotVector | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | Nightly macOS icon set, 16 to 1024 px |
| `assets/app-icon/pilotvector-nightly.ico` | Project owner (upstream authors) | Recoloured from the stable app tile by `packaging/nightly-icons.py`, original artwork drawn in DeskPilot for PilotVector | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | Nightly Windows icons, 16 to 256 px |
| `assets/app-icon/pilotvector-nightly.png` | Project owner (upstream authors) | Recoloured from the stable app tile by `packaging/nightly-icons.py`, original artwork drawn in DeskPilot for PilotVector | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | Nightly feed art and window icon, 1024 px |
| `assets/app-icon/pilotvector-small.svg` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector.icns` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector.ico` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `assets/app-icon/pilotvector.svg` | Project owner (upstream authors) | Original artwork drawn in DeskPilot for PilotVector, vectorised and rendered by `packaging/icons.sh` | MIT OR Apache-2.0 (`assets/app-icon/LICENSE.txt`) | App icon (engraved dragon) |
| `packaging/macos/dmg/background.svg` | Xus Badia (contributed in #493) | Original artwork for PilotVector's DMG window; links the app icon `assets/app-icon/pilotvector-small.svg` | MIT OR Apache-2.0 (licensed by the contributor under the project licence) | DMG background source. Text in Inter and JetBrains Mono (OFL-1.1, `assets/fonts`), not embedded; paper grain generated by an SVG `feTurbulence` filter |
| `packaging/macos/dmg/background.tiff` | Xus Badia (contributed in #493) | Rendered from `packaging/macos/dmg/background.svg` by `packaging/macos/dmg/generate.py` | MIT OR Apache-2.0 | 1x + 2x DMG background; includes the app icon (see its rows), text rendered from OFL-1.1 fonts and LittleCMS's built-in sRGB profile ("No copyright, use freely") |
| `packaging/macos/dmg/DS_Store` | Xus Badia (layout, #493) | Written by `packaging/macos/dmg/generate.py` | MIT OR Apache-2.0 | Finder view settings for the DMG (window, icon size and positions, background alias); no machine data |
| `assets/cursors/cursor-anchor-point.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-direct-anchor-selected.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-direct-anchor.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-loaded-text-link.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-loaded-text.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-bracket.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-edge.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-line-level.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-line-rising.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-ring.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-square.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-mark-star.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-pen-convert.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-pen-curvature.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-pen-join.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-pen-new.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/cursors/cursor-reshape-segment.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/fonts/Inter-Medium.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/Inter-Regular.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/Inter-SemiBold.ttf` | Rasmus Andersson / The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/JetBrainsMono-Regular.ttf` | The JetBrains Mono Project Authors | https://github.com/JetBrains/JetBrainsMono | OFL-1.1 (`assets/fonts/OFL-JetBrainsMono.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Bold.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-It.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Regular.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSans3-Semibold.ttf` | Paul D. Hunt / Adobe (released as open source) | https://github.com/adobe-fonts/source-sans | OFL-1.1 (`assets/fonts/OFL-SourceSans3.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/SourceSerif4-Regular.ttf` | Frank Grießhammer / Adobe (released as open source) | https://github.com/adobe-fonts/source-serif | OFL-1.1 (`assets/fonts/OFL-SourceSerif4.txt`) | Open-source typeface, not product iconography or artwork |
| `assets/fonts/OFL-Inter.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-JetBrainsMono.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-SourceSans3.txt` | (licence text) | upstream project | — |  |
| `assets/fonts/OFL-SourceSerif4.txt` | (licence text) | upstream project | — |  |
| `assets/icons/LICENSE-lucide.txt` | (licence text) | upstream project | — |  |
| `assets/icons/align-center-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-center-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-end-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-end-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-center.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-end.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-horizontal-justify-start.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-start-horizontal.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-start-vertical.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-center.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-end.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/align-vertical-justify-start.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/arrow-left-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/arrow-up-down.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/blend.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/brush.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chart-column.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-down.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-left.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevron-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevrons-left.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/chevrons-right.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/circle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/circle-off.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/clipboard-paste.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/cloud.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/combine.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/copy.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/dc-actions.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-bottom.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-center.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-hcenter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-left.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-right.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-top.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-al-vcenter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-align.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-artboard.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-key.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-alignto-selection.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-anchor.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-anchor-smooth.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-appearance.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arc.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arc-three-point.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | The Three-Point Arc tool: an arc through its two ends and a third point |
| `assets/icons/dc-arrow-down.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-extend.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-fill.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | The Selection and Direct Selection arrows' fill, painted black or white under their outline |
| `assets/icons/dc-arrow-left.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-right.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-tip.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-arrow-up.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-artboard.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-artboard-options.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-artboards.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-blend.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-blend-align-page.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/icons/dc-blend-align-path.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 | |
| `assets/icons/dc-bloat.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-blob-brush.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-butt.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-round.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cap-square.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-center-hide.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-center-show.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-circle-points.svg` | PilotVector contributors | Original work, drawn for PilotVector (a circle with three dots on its edge) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-clear.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-color-guide.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-contour.svg` | PilotVector contributors | Original work, drawn for PilotVector (a solid rounded square inside four corner arcs, its offset outline); not derived from any other application's icon | MIT OR Apache-2.0 |  |
| `assets/icons/dc-corner-tool.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-crystallize.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cube.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-curvature-circle.svg` | PilotVector contributors | Original work, drawn for PilotVector (an arch with the circle that touches it at its top, and that circle's center) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-cycle-sizes.svg` | PilotVector contributors | Original work, drawn for PilotVector (two stacked triangles, a panel's Cycle Display Sizes control) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dash-align.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dash-exact.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dimension.svg` | Osama Amin | Original work, drawn for PilotVector: a dimension line with arrowheads between two extension lines | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dir-off.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dir-on.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-direct.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-bottom.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-hcenter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-hspace.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-left.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-right.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-top.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-vcenter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-dist-vspace.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-behind.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-inside.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-draw-normal.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-ellipse.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-fill-area.svg` | PilotVector contributors | Original work, drawn for PilotVector: three crossing lines with the triangle they enclose filled | MIT OR Apache-2.0 |  |
| `assets/icons/dc-fill-none.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-filter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-flare.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-folder.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-free-distort.svg` | PilotVector contributors | Original work, drawn for PilotVector: a quadrilateral with a handle on each corner | MIT OR Apache-2.0 | |
| `assets/icons/dc-free-transform.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-fx.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-gamut.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-conic.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-diamond.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-freeform.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-linear.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-radial.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-across.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-along.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grad-stroke-within.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-gradient.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-area.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-bar.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-column.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-line.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-pie.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-radar.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-scatter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-stacked-bar.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graph-stacked-column.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-graphic-styles.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-grid-view.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-group-select.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-guide-horizontal.svg` | PilotVector contributors | Original work, drawn for PilotVector (a ruler down the left with a line across) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-guide-vertical.svg` | PilotVector contributors | Original work, drawn for PilotVector (a ruler along the top with a line down) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-help.svg` | PilotVector contributors | Original work, drawn for PilotVector (a question mark in a circle) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-bevel.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-miter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join-round.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-join.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-knife.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-lasso-enclosing.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-lasso-polygonal.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-lasso.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-line-cut.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-line.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-list-view.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-live-bucket.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-live-select.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mask-none.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-measure.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-measure-inspect.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mesh.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-mirror-cut.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-fill.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-item.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-new-stroke.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-objects-on-path.svg` | PilotVector contributors | Original work, drawn for PilotVector: three small squares along a curve | MIT OR Apache-2.0 |  |
| `assets/icons/dc-options.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-bullets.svg` | PilotVector contributors | Original work, drawn for PilotVector: three dots, each before a line | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-center.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-all.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-center.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-left.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-justify-right.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-left.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-ltr.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-numbers.svg` | PilotVector contributors | Original work, drawn for PilotVector: the digits 1, 2 and 3, each before a line | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-right.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-para-rtl.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-parametric-shape.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-path-eraser.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pathfinder.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-perspective-select.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-perspective.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-crop.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-divide.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-exclude.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-intersect.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-merge.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-minus-back.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-minus-front.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-outline.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-trim.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pf-unite.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-place-symbol.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-polar-grid.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-polygon.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-print-tiling.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-pucker.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-puppet.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-quick-pen.svg` | PilotVector contributors | Original work, drawn for PilotVector (a line and a half circle with a dot at each point) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rearrange.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-recolor-arrow.svg` | PilotVector contributors | Original work, drawn for PilotVector (a right arrow, a Recolor Artwork row that is recolored) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-recolor-arrow-off.svg` | PilotVector contributors | Original work, drawn for PilotVector (a dashed line without a head, a Recolor Artwork row that is excluded) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rect.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rect-cut.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rect-grid.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reference-point.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-remove-brush.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reshape.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-reverse.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rotate.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rotate-view.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rounded-rect.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rule-evenodd.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-rule-nonzero.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-scale.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-scallop.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-screen-mode.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-selection.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shape-builder.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shaper.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shared-edge.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-shear.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-slice-select.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-slice.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-slide-anchor.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-smooth.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-spiral.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-center.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-inside.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke-outside.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-stroke.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swap.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swatch-global.svg` | PilotVector contributors | Original work, drawn for PilotVector (a square with a filled corner, a global process color) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swatch-kinds.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swatch-process.svg` | PilotVector contributors | Original work, drawn for PilotVector (a square, a process color) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-swatch-spot.svg` | PilotVector contributors | Original work, drawn for PilotVector (a dot in a ring, a spot color) | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-screener.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-scruncher.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-shifter.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-sizer.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-spinner.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-sprayer.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-stainer.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-symbol-styler.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-tangent-circle.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-touch-type.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-transform-panel.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-transparency.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-twirl.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-area.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-path.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-vertical.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-vertical-area.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-type-vertical-path.svg` | PilotVector contributors (designed by ham9zah) | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-warp.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-width-profile.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-width.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-wrinkle.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-zoom-large.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/dc-zoom-small.svg` | PilotVector contributors | Original work, drawn for PilotVector | MIT OR Apache-2.0 |  |
| `assets/icons/ellipsis.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eraser.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eye-off.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/eye.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/file-plus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/flip-horizontal-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/flip-vertical-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/folder-open.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/frame.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/graduation-cap.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Learn panel, Explore tutorials button |
| `assets/icons/grid-3x3.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/group.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/hand.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/hexagon.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/history.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/house.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/image.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/info.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/lasso.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/layers.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/layout-grid.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/library.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/link-2-off.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/link.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/external-link.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) | Help → app page link |
| `assets/icons/git-branch.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Help → GitHub link |
| `assets/icons/globe.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Help → website link |
| `assets/icons/message-circle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Discord button and Help → Discord link |
| `assets/icons/lock-open.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/lock.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/map.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/maximize-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/menu.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/minus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/monitor.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/move-diagonal-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/move.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/paint-bucket.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/paintbrush.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/palette.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pen-tool.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pen-tool-add.svg` | Lucide Icons and Contributors; badge by PilotVector contributors | https://lucide.dev (lucide-static v1.49.0 `pen-tool`; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Lucide's pen-tool with a plus badge |
| `assets/icons/pen-tool-delete.svg` | Lucide Icons and Contributors; badge by PilotVector contributors | https://lucide.dev (lucide-static v1.49.0 `pen-tool`; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) | Lucide's pen-tool with a minus badge |
| `assets/icons/pencil.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pilcrow.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pin.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/pipette.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/plus.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/printer.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/redo-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-3d.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-ccw.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/rotate-cw.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/ruler.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/save.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/scaling.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/scissors.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/search.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/settings.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/shapes.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/share-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/slice.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/sparkles.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spline-pointer.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spline.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/spray-can.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/square-dashed.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/square.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-exclude.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-intersect.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-subtract.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squares-unite.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/squircle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/star.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/sun.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/swatch-book.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/text-cursor-input.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/tornado.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/trash-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/triangle.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/type.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/undo-2.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/ungroup.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/wand-sparkles.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/waves.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/x.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `assets/icons/zoom-in.svg` | Lucide Icons and Contributors | https://lucide.dev (lucide-static v1.49.0; header kept in file) | ISC; derived from Feather, also MIT (`assets/icons/LICENSE-lucide.txt`) |  |
| `docs/images/dusk-poster.png` | PilotVector contributors | Rendered by PilotVector from `examples/dusk-poster.pilotvector` | MIT OR Apache-2.0 |  |
| `examples/dusk-poster.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `examples/dusk-poster.svg` | PilotVector contributors | SVG export of the above | MIT OR Apache-2.0 |  |
| `docs/images/shot-1-neon.png` | PilotVector contributors | Screenshot of PilotVector itself (PilotVector/Lucide UI icons only), editing `examples/neon-drive.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-2-ribbons.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/ribbons.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-3-sheet.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/feature-sheet.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-4-bezier.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/feature-sheet.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-5-perspective.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/perspective-city.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-6-revolve.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/still-life.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/shot-7-dimensions.png` | PilotVector contributors | Screenshot of PilotVector itself, editing `examples/bracket-drawing.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/art-still-life.png` | PilotVector contributors | Rendered by PilotVector from `examples/still-life.pilotvector` | MIT OR Apache-2.0 |  |
| `examples/still-life.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `examples/bracket-drawing.pilotvector` | PilotVector contributors | Original drawing built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `docs/images/art-neon-drive.png` | PilotVector contributors | Rendered by PilotVector from `examples/neon-drive.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/art-ribbons.png` | PilotVector contributors | Rendered by PilotVector from `examples/ribbons.pilotvector` | MIT OR Apache-2.0 |  |
| `docs/images/art-pathfinder.png` | PilotVector contributors | Rendered by PilotVector from `examples/feature-sheet.pilotvector` (artboard 1) | MIT OR Apache-2.0 |  |
| `docs/images/art-mesh.png` | PilotVector contributors | Rendered by PilotVector from `examples/feature-sheet.pilotvector` (artboard 2) | MIT OR Apache-2.0 |  |
| `docs/images/art-repeat.png` | PilotVector contributors | Rendered by PilotVector from `examples/feature-sheet.pilotvector` (artboard 3) | MIT OR Apache-2.0 |  |
| `docs/images/art-envelope.png` | PilotVector contributors | Rendered by PilotVector from `examples/feature-sheet.pilotvector` (artboard 4) | MIT OR Apache-2.0 |  |
| `examples/neon-drive.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `examples/ribbons.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `examples/feature-sheet.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `examples/perspective-city.pilotvector` | PilotVector contributors | Original artwork built through the PilotVector command API | MIT OR Apache-2.0 |  |
| `crates/engine/tests/fixtures/jpeg2000/checker.jp2` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | a 2 × 2 checker encoded with FFmpeg's JPEG 2000 encoder; SHA-256 `3de9c2bb5b8aaec241d939b795002a68eb3d50e41d51c43368000804ad3de057` |
| `crates/engine/tests/fixtures/jpeg2000/checker-raw.j2k` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | a 2 × 2 checker encoded with FFmpeg's JPEG 2000 encoder; SHA-256 `76fa51ab8ccbc2534098b26b8e7fe16dd886e2b6298ba52d06a6b1bde9b61d9e` |
| `crates/engine/tests/fixtures/jpeg2000/checker-300ppi.jp2` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | a 2 × 2 checker encoded with FFmpeg's JPEG 2000 encoder; SHA-256 `1b1aeed8975d3cdc832da6ecf5855852d07d0c490105121e61a8aefb31af009b` |
| `crates/engine/tests/fixtures/heif/quadrants.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | 32 × 32 red, green, blue and white quadrants encoded with libheif's `heif-enc` 1.23.2 (x265); SHA-256 `122d14963fe899daa736cd216902cf4fc8f2192b3a0ba81f94004adcd71a0ff5` |
| `crates/engine/tests/fixtures/heif/quadrants-alpha.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the quadrants with a transparent right half, encoded with `heif-enc` 1.23.2; SHA-256 `55b5a537401ead742714c3a1bc526559ec8c1ba97cdb7f43ac63f4037167475b` |
| `crates/engine/tests/fixtures/heif/quadrants-10bit.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the quadrants at 10 bits, encoded with `heif-enc` 1.23.2; SHA-256 `11014848c6a838e5799d87e034eff1b06b816712ed70ba451bd582d72741774f` |
| `crates/engine/tests/fixtures/heif/quadrants-grid.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | 128 × 128 quadrants as a 2 × 2 grid of 64 × 64 tiles, encoded with `heif-enc` 1.23.2; SHA-256 `5802f8715110954eb9c58d4bdcc10d1200426a48cf726f1b88dfb60da825ba7a` |
| `crates/engine/tests/fixtures/heif/quadrants-300ppi.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the quadrants with EXIF resolution tags of 300 ppi, encoded with `heif-enc` 1.23.2; SHA-256 `6a344a6de04fc5fceaee46b6e0028b12478c90bdcb6f6f14ed8c86a44cb203d7` |
| `crates/engine/tests/fixtures/heif/wide-rotated.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | 32 × 16 red and blue halves stored with a quarter-turn rotation, encoded with `heif-enc` 1.23.2; SHA-256 `e3a2c3a9beb4066c13d6deb8e1311805c6aac485fde8784f1ee317dd95b89973` |
| `crates/engine/tests/fixtures/heif/wide-rotated-300x150.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the rotated halves with EXIF resolution tags of 300 ppi across and 150 ppi down, encoded with `heif-enc` 1.23.2; SHA-256 `79ad7945cd2c1ea9d3e70ac9b93d9a162fd8ce37541a0f3de44e12f04745921d` |
| `crates/engine/tests/fixtures/heif/tones.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | 32 × 32 quadrants of four mid tones, encoded with `heif-enc` 1.23.2; SHA-256 `29ed7d75fbfbc4c298eb2da3a6b62625a150cd6bfe5b7ff1d847437501b1b4b1` |
| `crates/engine/tests/fixtures/heif/tones-p3-nclx.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the tones labeled Display P3 in an `nclx` color box, encoded with `heif-enc` 1.23.2; SHA-256 `baeb32ffa58ac1ac29a00c9e388b9281f4acb4695c4681e4933d0ad061447101` |
| `crates/engine/tests/fixtures/heif/tones-p3-icc.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the tones with PilotVector's own Display P3 ICC profile (`pilotvector_color::cms::icc_bytes`), encoded with `heif-enc` 1.23.2; SHA-256 `472e1a123b9515926a8985a04c3f680387e8c410dbf8f7ff0cfb8cb99c89e93b` |
| `crates/engine/tests/fixtures/heif/tones-p3-icc-only.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | the tones with PilotVector's own Display P3 ICC profile as their only color box, encoded with `heif-enc` 1.23.2; SHA-256 `2654fdd21e56641107db20b3f4d0a66a86420ac040d42ddf55e20f7e789d5c55` |
| `crates/engine/tests/fixtures/heif/quadrants-grid16.heic` | PilotVector contributors | Original test image authored for PilotVector's tests | MIT OR Apache-2.0 | 32 × 32 quadrants as a 2 × 2 grid of 16 × 16 tiles, each cropped from a 64 × 64 picture, encoded with `heif-enc` 1.23.2; SHA-256 `bd114ee66cdac10142729dc9dddfa1cd96993a5cefa54c2f25b65496652f007f` |

## Assets embedded by the PDF backend

The shared PDF backend keeps the existing standard-font and CMap features. These files remain in dependency sources; no font files are copied into this repository. Hashes identify the pinned dependency contents.

| Crate / file | Author | Source | Licence | SHA-256 | Use |
| --- | --- | --- | --- | --- | --- |
| `hayro-interpret 0.7.0 / assets/FoxitDingbats.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitDingbats.pfb | BSD-3-Clause | `845c752392b6c914fb989c75a08b7792b88f542d2499042ef2889f8c814a16ed` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixed.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitFixed.pfb | BSD-3-Clause | `b6c8fe53f134b8b6d4578cd2d544df4cee9624c4efa8d51a560fb40ea296101b` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitFixedBold.pfb | BSD-3-Clause | `f1b7159702973f54fc86254ea38bcf3712b2a736eb3a0995751e9f4bb45ad603` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitFixedBoldItalic.pfb | BSD-3-Clause | `8a000945843bd31add06aee63bf9fd41b7578b4f3242a4b7cd46349ad9d24d4d` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitFixedItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitFixedItalic.pfb | BSD-3-Clause | `5007faf8320fa1fcc08b8894b356ad976f60b992ba29ee5272578bbdebaf3876` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSans.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSans.pfb | BSD-3-Clause | `a02339e95d20db14cbdfc1c6baf359cd36a091d5434925c3a4040f60e1a1af9e` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSansBold.pfb | BSD-3-Clause | `7bdfa36de1d5757dcfaf8b8a4be95c6e41c40fa70dbed9d78bf979a7b9959054` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSansBoldItalic.pfb | BSD-3-Clause | `555ce45924338e2e4b32821910221ce85da691fd59a9723c4c971a7c5627fc8b` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSansItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSansItalic.pfb | BSD-3-Clause | `7751cbefeda351708dae8c4a88db043411bc39ab2ae2097685da845d4d16f307` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerif.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSerif.pfb | BSD-3-Clause | `4f57d2b9d884af8f907bf22df6019b52d86cbf6214fdbd02b1ae05472a543f35` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifBold.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSerifBold.pfb | BSD-3-Clause | `0bdf4b04e964139818d51eda03d566ba999fc3ba2421b1c6c51f9dc969022e80` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifBoldItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSerifBoldItalic.pfb | BSD-3-Clause | `a406cac82583bf98175cb62c87ed5e95c45fbb34eece63a10b0a13e793cb2e10` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSerifItalic.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSerifItalic.pfb | BSD-3-Clause | `610ae0687198045c4db5d1a6650fd5e92536631706382eb8b72e38df578d0ae9` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/FoxitSymbol.pfb` | Foxit Software Inc. / PDFium Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/FoxitSymbol.pfb | BSD-3-Clause | `47967d055530e7357088a08403115425643ec2cdfd6201ba8af0fbd7116c1539` | Renders non-embedded standard-14 fonts (pinned hayro-interpret) |
| `hayro-interpret 0.7.0 / assets/CGATS001Compat-v2-micro.icc` | Clinton Ingram (saucecontrol/Compact-ICC-Profiles) | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/assets/CGATS001Compat-v2-micro.icc | CC0-1.0 | `73e1ba37d2bad5bab2a964f40a9eed96209666efc067c3322626214bbef234a0` | Default CMYK colour conversion (pinned hayro-interpret) |
| `hayro-cmap 0.1.0 / assets/cmaps.brotli` | Adobe | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-cmap/assets/cmaps.brotli | BSD-3-Clause | `ddf37af521d904d5646c2fc37b2b7e912dc1b56f0d210190b61f598154758e46` | Character-code mapping tables required to read CJK PDFs. Non-visual dependency data; existing embedding unchanged |
| `hayro-interpret 0.7.0 / src/font/generated/metrics.rs` | Adobe (Core 14 AFM metrics, PDF specification encodings); tables by The Hayro Authors | https://github.com/storytold/craft-libs/blob/9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb/vendor/hayro-interpret/src/font/generated/metrics.rs | MIT OR Apache-2.0 | `2ec9e608573eda459de1e1d9bda3bb494315e36bee885acc88912a11fe0caa41` | Glyph widths and encodings for non-embedded standard fonts. Non-visual dependency data; existing embedding unchanged |
