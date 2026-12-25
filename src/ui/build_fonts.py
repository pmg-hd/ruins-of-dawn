#!/usr/bin/env python3
"""Builds the two game fonts in assets/ui from their Google Fonts originals.

    build_fonts.py Marcellus-Regular.ttf 'Nunito[wght].ttf' assets/ui

fontdue renders neither variable fonts nor GPOS kerning, so this pins the weight, keeps Latin-1 plus
typographic punctuation, and copies the kerning pairs to a classic `kern` table. The results are renamed
because the OFL reserves the name "Marcellus" for the unmodified font. Needs fonttools.
"""
import pathlib
import sys

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib.instancer import instantiateVariableFont

CHARSET = [*range(0x20, 0x7F), *range(0xA0, 0x100), *map(ord, "–—‘’“”…•")]
NUNITO_WEIGHT = 640
MAX_PAIRS = 10000  # a format 0 table stores its length in 16 bits


def subset(font):
    options = Options()
    options.layout_features = ["kern"]
    options.name_IDs = ["*"]
    options.hinting = False
    s = Subsetter(options)
    s.populate(unicodes=CHARSET)
    s.subset(font)


def kern_subtables(font):
    gpos = font["GPOS"].table
    indices = {i for f in gpos.FeatureList.FeatureRecord if f.FeatureTag == "kern" for i in f.Feature.LookupListIndex}
    for i in sorted(indices):
        subtables = gpos.LookupList.Lookup[i].SubTable
        yield [getattr(s, "ExtSubTable", s) for s in subtables]


def pair_advance(subtable, left, right):
    """Advance change for a pair, or None when this subtable does not decide it."""
    if left not in subtable.Coverage.glyphs:
        return None
    if subtable.Format == 1:
        pairs = subtable.PairSet[subtable.Coverage.glyphs.index(left)].PairValueRecord
        record = next((p for p in pairs if p.SecondGlyph == right), None)
        if record is None:
            return None
    else:
        class1 = subtable.ClassDef1.classDefs.get(left, 0)
        class2 = subtable.ClassDef2.classDefs.get(right, 0)
        record = subtable.Class1Record[class1].Class2Record[class2]
    return getattr(record.Value1, "XAdvance", 0) if record.Value1 else 0


def kerning(font):
    glyphs = sorted(set(font.getBestCmap().values()))
    lookups = list(kern_subtables(font))
    pairs = {}
    for left in glyphs:
        for right in glyphs:
            total = 0
            for subtables in lookups:
                total += next((v for s in subtables if (v := pair_advance(s, left, right)) is not None), 0)
            if abs(total) > font["head"].unitsPerEm * 0.004:
                pairs[left, right] = total
    strongest = sorted(pairs, key=lambda p: -abs(pairs[p]))[:MAX_PAIRS]
    return {p: pairs[p] for p in strongest}


def add_kern_table(font, pairs):
    table = KernTable_format_0()
    table.coverage, table.version, table.format, table.kernTable = 1, 0, 0, pairs
    font["kern"] = newTable("kern")
    font["kern"].version, font["kern"].kernTables = 0, [table]
    for tag in ("GPOS", "GSUB", "GDEF"):
        if tag in font:
            del font[tag]


def rename(font, family):
    names = {1: family, 2: "Regular", 3: f"{family} 1.0", 4: family, 6: family.replace(" ", ""), 16: family, 17: "Regular"}
    for record in font["name"].names:
        if record.nameID in names:
            record.string = names[record.nameID]


def build(font, family, target):
    subset(font)
    pairs = kerning(font)
    add_kern_table(font, pairs)
    rename(font, family)
    font.save(target)
    print(target, target.stat().st_size, "bytes,", len(pairs), "kerning pairs")


def main():
    marcellus, nunito, out = sys.argv[1:]
    out = pathlib.Path(out)
    build(TTFont(marcellus), "Dawn Display", out / "dawn-display.ttf")
    build(instantiateVariableFont(TTFont(nunito), {"wght": NUNITO_WEIGHT}), "Dawn Sans", out / "dawn-sans.ttf")


if __name__ == "__main__":
    main()
