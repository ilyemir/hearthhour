"""Draws the two launcher icons on a 32x32 grid and scales them up without smoothing.
Usage: python3 tools/logos.py hearthhour.png vigil.png"""
import sys
from PIL import Image, ImageDraw

N = 32

def tile(bg, edge):
    im = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([0, 0, 31, 31], 6, fill=edge)
    d.rounded_rectangle([1, 1, 30, 30], 5, fill=bg)
    return im, d

def art(d, rows, colours, x, y):
    for j, row in enumerate(rows):
        for i, c in enumerate(row):
            if c != '.':
                d.point((x + i, y + j), fill=colours[c])

def hearthhour():
    """An hourglass whose sand is embers."""
    im, d = tile('#241a2e', '#c8862f')
    art(d, [
        "WWWWWWWWWWWWWWWW",
        "wwwwwwwwwwwwwwww",
        ".gssssssssssssg.",
        ".g............g.",
        ".gyyyyyyyyyyyyg.",
        "..goooooooooog..",
        "...groooooorg...",
        "....grroorrg....",
        ".....grrrrg.....",
        "......gyyg......",
        "......gyyg......",
        ".....g.yy.g.....",
        "....g..oo..g....",
        "...g...yy...g...",
        "..g...ryyr...g..",
        ".g...royyor...g.",
        ".g..rooyyoor..g.",
        ".grrooyyyyoorrg.",
        ".gssssssssssssg.",
        "WWWWWWWWWWWWWWWW",
        "wwwwwwwwwwwwwwww",
    ], {'W': '#c78a52', 'w': '#7a4a2e', 'g': '#a9d8e0', 's': '#6f93a8', 'y': '#ffe08a', 'o': '#f79a32', 'r': '#c4431f'}, 8, 5)
    return im

def vigil():
    """A candle keeping watch under a crescent moon."""
    im, d = tile('#131a33', '#5c6fb0')
    art(d, [
        "..mmm",
        ".mm..",
        "mm...",
        "mm...",
        "mm...",
        ".mm..",
        "..mmm",
    ], {'m': '#e8e4c8'}, 5, 5)
    art(d, [
        "...o...",
        "...o...",
        "..oyo..",
        "..oyo..",
        ".oyWyo.",
        ".oyWyo.",
        ".royor.",
        "..rkr..",
        "...k...",
        "cccccch",
        "ccccchh",
        "cwcccch",
        "cwcccch",
        "cwcccch",
        "ccccchh",
        "ccccchh",
    ], {'o': '#f79a32', 'y': '#ffe08a', 'W': '#fffbe6', 'r': '#c4431f', 'k': '#2a1f1f', 'c': '#efe6d2', 'w': '#fffaf0', 'h': '#b9a98c'}, 15, 8)
    d.rectangle([11, 24, 25, 25], fill='#c8862f')
    d.rectangle([13, 26, 23, 26], fill='#7a4a2e')
    for p in ((25, 6), (27, 14), (7, 17), (13, 4)):
        d.point(p, fill='#8fa0d8')
    return im

for make, out in zip((hearthhour, vigil), sys.argv[1:]):
    make().resize((256, 256), Image.NEAREST).save(out)
