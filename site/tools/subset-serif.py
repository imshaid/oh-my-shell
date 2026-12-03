"""Makes the three Omsh Serif files of site/fonts from the upstream Source Serif 4 release.

usage: subset-serif.py UPSTREAM_OTF_DIR OUTDIR     (needs fontTools 4.69.1 and brotli; see site/fonts/README.txt)

Adobe reserves the font name "Source". A subset is a Modified Version (OFL FAQ 2.6), so the family,
full and PostScript names are changed to "Omsh Serif"; the copyright, trademark and license
entries are left as Adobe wrote them. Not part of the build: the generator only copies the files.
"""
import sys
from fontTools import subset
from fontTools.ttLib import TTFont

SRC = sys.argv[1]
OUT = sys.argv[2]
FAMILY = "Omsh Serif"
PS = "OmshSerif"
# (upstream file, output name, subfamily, postscript style)
FILES = [("SourceSerif4-Regular.otf", "omsh-serif-latin-400-normal.woff2", "Regular", "Regular"),
         ("SourceSerif4-It.otf", "omsh-serif-latin-400-italic.woff2", "Italic", "Italic"),
         ("SourceSerif4-Semibold.otf", "omsh-serif-latin-600-normal.woff2", "Semibold", "Semibold")]
RANGES = ("0020-007E,00A0-00FF,0131,0152-0153,2010-2015,2018-201E,2020-2022,2026,2030,2032-2033,"
          "2039-203A,2044,20AC,2122,2190-2193,2212,2264-2265,00D7")
unicodes = subset.parse_unicodes(RANGES)
for src, out, sub, ps_style in FILES:
    opts = subset.Options()
    opts.flavor = "woff2"
    opts.hinting = False
    opts.layout_features = ["*"]
    opts.name_IDs = ["*"]
    opts.name_languages = ["*"]
    opts.notdef_outline = True
    font = subset.load_font(f"{SRC}/{src}", opts)
    s = subset.Subsetter(opts)
    s.populate(unicodes=unicodes)
    s.subset(font)
    # Rename: Adobe reserves the name "Source" (OFL FAQ 2.6 and 3.1: a subset is a Modified
    # Version and may not use it). Copyright (0), trademark (7), designer (8, 9), URL (11),
    # license (13, 14) stay as upstream wrote them.
    old_ps = src[:-4]
    new_ps = f"{PS}-{ps_style}"
    full = FAMILY if ps_style == "Regular" else f"{FAMILY} {sub}"
    for rec in list(font["name"].names):
        if rec.nameID in (1, 16):
            rec.string = FAMILY
        elif rec.nameID == 4:
            rec.string = full
        elif rec.nameID == 6:
            rec.string = new_ps
        elif rec.nameID == 3:
            rec.string = str(rec).replace(old_ps, new_ps)
    font["name"].names = [r for r in font["name"].names if r.nameID not in (16, 17, 21, 22)]
    # nameID 2 = subfamily; for Semibold keep 1 = "Omsh Serif Semibold", 2 = Regular style linking
    if ps_style == "Semibold":
        for rec in font["name"].names:
            if rec.nameID == 1:
                rec.string = f"{FAMILY} Semibold"
            if rec.nameID == 2:
                rec.string = "Regular"
        font["name"].setName(FAMILY, 16, 3, 1, 0x409)
        font["name"].setName("Semibold", 17, 3, 1, 0x409)
    cff = font["CFF "].cff
    cff.fontNames = [new_ps]
    top = cff[new_ps] if new_ps in cff.keys() else cff[cff.fontNames[0]]
    top.FullName = full
    top.FamilyName = FAMILY
    # the PostScript font name of the CFF table must follow
    subset.save_font(font, f"{OUT}/{out}", opts)
    print("wrote", out)
