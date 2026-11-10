import sys
import tempfile
import threading
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from processor import build_winemoji, load_selections
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.ttLib import TTFont

EMOJI = str(Path(__file__).resolve().parents[1] / 'assets/NotoEmoji.ttf')


def make_base(path, upem=1000, cff=False):
    builder = FontBuilder(upem, isTTF=not cff)
    builder.setupGlyphOrder(['.notdef', 'A'])
    builder.setupCharacterMap({65: 'A'})
    if cff:
        glyphs = {}
        for name in ['.notdef', 'A']:
            pen = T2CharStringPen(600, None)
            pen.moveTo((100, 0))
            pen.curveTo((100, 400), (200, 700), (300, 700))
            pen.lineTo((500, 0))
            pen.closePath()
            glyphs[name] = pen.getCharString()
        builder.setupCFF('Inspection', {'FullName': 'Inspection', 'FamilyName': 'Inspection',
                                     'Weight': 'Regular'}, glyphs, {})
    else:
        glyphs = {}
        for name in ['.notdef', 'A']:
            pen = TTGlyphPen(None)
            pen.moveTo((100, 0)); pen.lineTo((300, 700)); pen.lineTo((500, 0)); pen.closePath()
            glyphs[name] = pen.glyph()
        builder.setupGlyf(glyphs)
    builder.setupHorizontalMetrics({name: (600, 100) for name in ['.notdef', 'A']})
    builder.setupHorizontalHeader(ascent=800, descent=-200)
    builder.setupNameTable({'familyName': 'Inspection', 'styleName': 'Regular',
                           'psName': 'Inspection', 'fullName': 'Inspection Regular',
                           'typographicFamily': 'Inspection', 'typographicSubfamily': 'Regular'})
    builder.setupOS2(sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200)
    builder.setupPost()
    builder.save(path)


class BuildTests(unittest.TestCase):
    def test_concurrent_scaling_names_and_selections(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            barrier = threading.Barrier(2, timeout=60)
            def run(upem):
                directory = root / str(upem); directory.mkdir()
                base = directory / 'base.ttf'; make_base(base, upem)
                output = directory / 'same.ttf'
                def progress(message):
                    if message.startswith('[3/4]'):
                        barrier.wait()
                build_winemoji(str(base), EMOJI, str(output), progress)
                with TTFont(output) as font, TTFont(EMOJI) as source:
                    cmap = font.getBestCmap()
                    for low, cp in load_selections().items():
                        self.assertEqual(cmap[low], cmap[cp])
                    self.assertIn(0x2764, cmap)
                    self.assertEqual(font['head'].unitsPerEm, upem)
                    for name_id in (1, 4, 6, 16):
                        self.assertIn('Winemoji', font['name'].getDebugName(name_id))
                    family = font['glyf'][cmap[0x1F46A]]
                    reference = source['glyf'][source.getBestCmap()[0x1F46A]]
                    ratio = upem / source['head'].unitsPerEm
                    self.assertAlmostEqual(family.xMax - family.xMin,
                                           (reference.xMax - reference.xMin) * ratio, delta=3)
                    for actual, expected in zip(family.components, reference.components):
                        self.assertAlmostEqual(actual.x, expected.x * ratio, delta=1)
                    self.assertEqual(font['hhea'].ascent, 800)
                self.assertFalse(list(directory.glob('.winemoji-*')))
            with ThreadPoolExecutor(max_workers=2) as executor:
                list(executor.map(run, (1000, 2048)))

    def test_static_cff_otf_converts(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp); base = root / 'base.otf'; output = root / 'output.ttf'
            make_base(base, cff=True)
            build_winemoji(str(base), EMOJI, str(output))
            with TTFont(output) as font:
                self.assertIn('glyf', font)
                self.assertNotIn('CFF ', font)
                self.assertIn(65, font.getBestCmap())
                self.assertIn(0x2764, font.getBestCmap())
                glyph = font['glyf'][font.getBestCmap()[65]]
                self.assertGreater(glyph.numberOfContours, 0)
                self.assertTrue(any(not (flag & 1) for flag in glyph.flags))

    def test_failure_preserves_existing_output_and_cleans_temporary_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp); base = root / 'base.ttf'; output = root / 'output.ttf'
            make_base(base); output.write_bytes(b'previous output')
            with patch('fontTools.subset.Subsetter.subset', side_effect=RuntimeError('test failure')):
                with self.assertRaisesRegex(RuntimeError, 'test failure'):
                    build_winemoji(str(base), EMOJI, str(output))
            self.assertEqual(output.read_bytes(), b'previous output')
            self.assertFalse(list(root.glob('.winemoji-*')))


if __name__ == '__main__':
    unittest.main()
