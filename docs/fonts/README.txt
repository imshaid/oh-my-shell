Fonts of this site (served from this site only, nothing from another host)

Omsh Serif  (body text)   a subset of Source Serif 4, version 4.005R, Adobe, SIL Open Font License 1.1
  from https://github.com/adobe-fonts/source-serif/releases/tag/4.005R
  file source-serif-4.005_Desktop.zip, sha256 549fdb8f9a682bd06944298621404969f6de77c2e422ff3b8244a1dcd6a0c425
  used: OTF/SourceSerif4-Regular, -It, -Semibold
  license text: LICENSE-Omsh-Serif.txt (Adobe's text, unchanged)
  Adobe declares the Reserved Font Name "Source". A subset is a Modified Version (OFL FAQ 2.6: removing
  unused glyphs from a font is a modification), and a Modified Version may not use a Reserved Font
  Name (OFL section 3, FAQ 3.1). So these files are renamed: the family, full and PostScript names
  (name table IDs 1, 3, 4, 6, 16, 17, and the names inside the CFF table) read "Omsh Serif", and the
  file names do not contain "source". The copyright line (which carries the reserved name), the
  trademark line, the designer, the URL and the license entries of the name table are Adobe's, as
  they were. The renamed font is not made or endorsed by Adobe.

JetBrains Mono  (code and terminals)   version 2.304, JetBrains, SIL Open Font License 1.1
  from https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304
  file JetBrainsMono-2.304.zip, sha256 6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf
  used: fonts/ttf/JetBrainsMono-Regular, -Medium, -Bold
  license text: LICENSE-JetBrains-Mono.txt

Changes made to the files: a glyph subset, the conversion to WOFF2, and (Omsh Serif only) the rename
above (fontTools 4.69.1, hinting dropped, all layout features kept, no outline changed). Subsets:
  serif  U+0020-007E U+00A0-00FF U+0131 U+0152-0153 U+2010-2015 U+2018-201E U+2020-2022 U+2026
         U+2030 U+2032-2033 U+2039-203A U+2044 U+20AC U+2122 U+2190-2193 U+2212 U+2264-2265 U+00D7
  mono   the same Latin, plus arrows U+2190-21FF, box drawing and blocks U+2500-259F, shapes
         U+25A0-25FF, U+2713 U+2714 U+2717 U+2718 U+276F (the signs the terminal captures use)
The subsetting script is site/tools/subset-serif.py (not part of the build; the generator only copies
these files). Its venv and the upstream zips are not kept in the repository.

JetBrains Mono declares no Reserved Font Name, so its subset keeps the upstream name.

The sha256 of the files in this folder:
  b99d71b5bb56a733efbec716e8e412c9a491fd8ea4d51b96dcb2765e15ee22cc  jetbrains-mono-latin-400-normal.woff2
  65c86946a82aea4e9feb80b7b9ff7af1f20ebeb4eb5bfe2ff71b2d53f032b75f  jetbrains-mono-latin-500-normal.woff2
  a2ee8d7dae7f5e7219930d1c01d56f02425f3d9426519c2f9fdb05ca711ab448  jetbrains-mono-latin-700-normal.woff2
  7eb9ed6c470372beb60f0a09985b5dc79d6acaf23633d99ba3bd6ce0ee5a5c69  omsh-serif-latin-400-italic.woff2
  98983d18c7e8430f5ed179f9984432f64d1e7ff4bbbec46d9ebc53980235de34  omsh-serif-latin-400-normal.woff2
  16aeab813bcbf6863ad30b026370d6cec9a31089128d91ad70af23e44c24b474  omsh-serif-latin-600-normal.woff2
