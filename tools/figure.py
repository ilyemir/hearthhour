"""Draws the smoker on the balcony: vector shapes, cut to hard pixels, then lit by the city.
Usage: python3 tools/figure.py assets/figure.png      (6 frames of 84x116: 2 poses x 3 hair sways)"""
import sys, cv2, numpy as np
from PIL import Image, ImageDraw
W, H, K = 84, 116, 8

def shape(pts, smooth=2):
    p = [np.array(q, float) for q in pts]
    for _ in range(smooth):            # Chaikin: corners become curves
        p = [v for i in range(len(p)) for v in (p[i] * .75 + p[(i + 1) % len(p)] * .25, p[i] * .25 + p[(i + 1) % len(p)] * .75)]
    im = Image.new('L', (W * K, H * K)); ImageDraw.Draw(im).polygon([tuple(q * K) for q in p], fill=255)
    return np.asarray(im.resize((W, H), Image.BOX)) > 127
def limb(*seg):
    im = Image.new('L', (W * K, H * K)); d = ImageDraw.Draw(im)
    for (a, ra), (b, rb) in zip(seg, seg[1:]):
        for t in np.linspace(0, 1, 60):
            x, y, r = [(1 - t) * u + t * v for u, v in ((a[0], b[0]), (a[1], b[1]), (ra, rb))]
            d.ellipse([(x - r) * K, (y - r) * K, (x + r) * K, (y + r) * K], fill=255)
    return np.asarray(im.resize((W, H), Image.BOX)) > 127
def lit(img, al, m, ramp, bias=0.0, outline=True):
    """Four tones from the slope of the form: lit from the street below right, cold sky above left."""
    d = cv2.distanceTransform(np.pad(m, 1).astype('uint8'), cv2.DIST_L2, 5)[1:-1, 1:-1]
    d = cv2.GaussianBlur(np.minimum(d, 5), (0, 0), 1.3); gy, gx = np.gradient(d)
    v = -gx * .8 - gy * .1 + bias
    t = np.digitize(v, [-.32, .10, .45])
    img[m] = np.array(ramp)[t][m]; 
    if outline:
        e = m & ~(cv2.erode(np.pad(m, 1).astype('uint8'), np.ones((3, 3)))[1:-1, 1:-1] > 0) & al
        img[e] = ramp[0]
    al |= m
hx = lambda s: tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))
JACKET = [hx(c) for c in ('14211f', '22382f', '3a5a48', '5f8468')]     # a waxed green parka
DARK = [hx(c) for c in ('0a0d14', '121722', '1d2532', '34414e')]
BOOT = [hx(c) for c in ('07090e', '10141c', '1b212b', '3b4650')]
HAIR = [hx(c) for c in ('1a1012', '33201c', '553426', '8a5636')]
SKIN = [hx(c) for c in ('4a2c2c', '7c4a3c', 'b87a58', 'e0a67c')]

def frame(pose, sway):
    img = np.zeros((H, W, 3), 'uint8'); al = np.zeros((H, W), bool); s = sway - 1
    ox = 10
    P = lambda *q: [(x + ox, y) for x, y in q]
    L = lambda *q: [((x + ox, y), r) for x, y, r in q]
    # Legs: weight on the left one, the right crossed behind on its toe
    lit(img, al, limb(*L((36.5, 61, 6.2), (38, 81, 4.2), (33, 102, 2.9))), DARK)
    lit(img, al, limb(*L((25, 61, 6.4), (24.5, 82, 4.3), (24.5, 104, 3.1))), DARK)
    lit(img, al, shape(P((19.5, 97), (29.5, 97), (30, 112), (17.5, 112), (18, 107)), 1), BOOT)
    lit(img, al, shape(P((29, 96), (37.5, 97), (37, 108), (33.5, 113), (29.5, 111), (29.5, 104)), 1), BOOT)
    lit(img, al, shape(P((21, 50), (40, 50), (43.5, 59), (42.5, 66), (31, 69), (19, 66), (17.5, 59))), DARK)
    for x, y in ((31, 60), (31, 63), (31, 66), (24, 74), (25, 75), (37, 76), (38, 77), (23, 90), (24, 91), (35, 91)): img[y, x + ox] = DARK[0]
    for x in range(20, 42): img[56, x + ox] = hx('2a2024')          # belt
    img[56, 24 + ox] = hx('8f8a80'); img[57, 40 + ox] = hx('c0503e')
    # Left arm leans on the rail
    lit(img, al, limb(*L((19, 32, 4.4), (10, 40.5, 3.6), (4.5, 39.5, 2.8))), JACKET, -.1)
    lit(img, al, limb(*L((3, 39.5, 1.9), (1, 40, 1.4))), SKIN, -.3)
    # Parka down to the thighs, drawn in at the waist, split at the back
    lit(img, al, shape(P((21, 27), (39, 27), (44, 31), (42.5, 42), (40.5, 51), (45, 70 + s * .5), (31, 72), (16, 70), (20.5, 51), (18.5, 42), (17, 31))), JACKET)
    for y in range(58, 72): img[y, 30 + ox] = JACKET[0]
    for x in range(21, 41): img[51, x + ox] = JACKET[0]
    for a, b in (((20, 47), (26, 44)), ((40, 48), (35, 45)), ((22, 56), (20, 66)), ((38, 55), (41, 66)), ((26, 53), (25, 60)), ((35, 53), (36, 61))):
        for t in np.linspace(0, 1, 12): img[int(a[1] + (b[1] - a[1]) * t), int(a[0] + (b[0] - a[0]) * t) + ox] = JACKET[0]
    # Right arm and the cigarette
    if pose == 0:
        lit(img, al, limb(*L((42.5, 32, 4.6), (51, 41, 3.8), (58.5, 39, 2.9))), JACKET, .1)
        lit(img, al, limb(*L((60.5, 38.5, 2.2), (63, 37, 1.7))), SKIN)
        cig = ((64, 36), (65, 35), (66, 35))
    else:
        lit(img, al, limb(*L((42.5, 32, 4.6), (52.5, 40, 3.8), (47, 27, 2.9))), JACKET, .1)
        lit(img, al, limb(*L((45.5, 24, 2.3), (43.5, 20.5, 1.8))), SKIN)
        cig = ((43, 18), (43, 17), (44, 16))
    # Neck, small head, loose knot of hair with strands the wind lifts
    e = [0, 1.2, 2.4][sway]
    lit(img, al, limb(*L((30, 18, 3), (30, 26, 3.4))), SKIN, -.4)
    lit(img, al, shape(P((30, 5.5), (24.5, 7.5), (22.8, 13), (24, 19), (27.5, 21.5), (30.5, 22.5), (33.5, 21.5), (36.6, 19), (37.6, 13), (35.8, 7.5))), HAIR)
    lit(img, al, shape(P((28.4, 1.8), (32.8, 1.5), (35.2, 4), (33.8, 7), (28.4, 7.2), (26, 4))), HAIR, .1)
    for (x0, y0, x1, y1, t) in ((25, 17, 29, 8, 0), (35, 17, 32, 8, 2), (30, 20, 30, 9, 0), (27, 19, 30, 9, 2), (28, 3, 33, 5, 0), (30, 7, 34, 6, 0)):
        for t_ in np.linspace(0, 1, 20):
            x, y = int(x0 + (x1 - x0) * t_ + .5) + ox, int(y0 + (y1 - y0) * t_ + .5)
            if al[y, x]: img[y, x] = HAIR[t]
    for (x0, y0, x1, y1) in ((36, 17, 39 + e, 21 - e * .6), (34, 20, 37 + e, 24 - e * .5), (34, 2, 38 + e, 1)):
        for t_ in np.linspace(0, 1, 10):
            x, y = int(x0 + (x1 - x0) * t_ + .5) + ox, int(y0 + (y1 - y0) * t_ + .5); img[y, x] = HAIR[1]; al[y, x] = True
    # Hood lying on the shoulders
    lit(img, al, shape(P((21, 25), (30, 22.5), (39.5, 25), (41.5, 30), (36, 36.5), (30, 39), (24, 36.5), (18.8, 30))), JACKET, .06)
    for x in range(24, 38): img[27 + abs(x - 30) // 5, x + ox] = JACKET[0]
    # Rim light: coral from the streets on the right, cold cyan on the left
    er_r = al & ~np.roll(al, -1, 1); er_l = al & ~np.roll(al, 1, 1)
    yy = np.mgrid[0:H, 0:W][0]
    img[er_r & (yy < 100)] = (img[er_r & (yy < 100)] * .35 + np.array(hx('ff8a5c')) * .72).clip(0, 255)
    img[er_l & (yy < 104)] = (img[er_l & (yy < 104)] * .5 + np.array(hx('3fa0b0')) * .50).clip(0, 255)
    for i, (x, y) in enumerate(cig):
        img[y, x + ox] = hx('fff0d8') if i < 2 else hx('ff6a2a'); al[y, x + ox] = True
    return np.dstack([img, al * np.uint8(255)])

if __name__ == '__main__':
    Image.fromarray(np.hstack([frame(p, s) for p in (0, 1) for s in (0, 1, 2)])).save(sys.argv[1], optimize=True)
