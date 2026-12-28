"""Turns the 640x360 source paintings into the layered plates the app animates.
Usage: python3 tools/plates.py <source folder> assets/
Needs numpy, Pillow and opencv-python-headless.

Each plate is RGBA. Alpha is a layer code, not transparency:
  255 indoors / solid   250 outdoors (sky, city, weather)   245 breathing body   240 traffic gap
"""
import sys, cv2, numpy as np
from PIL import Image, ImageDraw
SRC, OUT = sys.argv[1].rstrip('/')+'/', sys.argv[2].rstrip('/')+'/'
rng = np.random.default_rng(7)

def load(n): return np.asarray(Image.open(SRC+n+'.png').convert('RGB')).copy()
def poly(*ps):
    m = Image.new('L', (640, 360)); d = ImageDraw.Draw(m)
    for p in ps: d.polygon(p, fill=255)
    return np.asarray(m) > 0
def box(x, y, w, h): return poly([(x, y), (x+w-1, y), (x+w-1, y+h-1), (x, y+h-1)])
def lum(a): return a.astype(int) @ np.array([3, 6, 1]) // 10
def inpaint(a, m, r=4): return cv2.inpaint(a, (m*255).astype('uint8'), r, cv2.INPAINT_TELEA)
def despeckle(a, where, k=5, t=10):
    """Removes baked-in rain and snow: pixels brighter than their surroundings."""
    med = cv2.medianBlur(a, k); m = (lum(a) - lum(med) > t) & where
    m = cv2.dilate(m.astype('uint8'), np.ones((2, 2))) > 0
    a = a.copy(); a[m & where] = med[m & where]; return a
def save(n, a, layers):
    al = np.full((360, 640), 255, 'uint8')
    for code, m in layers: al[m] = code
    Image.fromarray(np.dstack([a, al])).save(OUT+n+'.png', optimize=True)
def clamp(a): return np.clip(a, 0, 255).astype('uint8')
Y, X = np.mgrid[0:360, 0:640]

# --- Knight -------------------------------------------------------------
a = load('knight')
fire = poly([(366, 268), (366, 236), (376, 205), (384, 178), (404, 178), (414, 205), (424, 236), (424, 268), (412, 277), (380, 277)])
hot = (a[..., 0].astype(int) - a[..., 2] > 95) & box(350, 165, 100, 115)
a = inpaint(a, fire | cv2.dilate(hot.astype('uint8'), np.ones((3, 3))).astype(bool) & box(350, 165, 100, 105), 5)
arch = poly([(440, 224), (440, 110), (441, 85), (452, 58), (470, 38), (492, 29), (512, 30), (535, 42), (552, 64), (561, 92), (562, 110), (562, 226), (520, 206), (470, 206)])
sky = arch & (a[..., 2].astype(int) - a[..., 0] > 22) & (Y < 205)
sky = cv2.morphologyEx(sky.astype('uint8'), cv2.MORPH_CLOSE, np.ones((3, 3))) > 0
body = poly([(154, 236), (154, 172), (184, 158), (184, 128), (204, 120), (226, 134), (226, 160), (250, 176), (262, 200), (252, 214), (236, 222), (225, 238)])
sky |= cv2.erode(arch.astype('uint8'), np.ones((5, 5))).astype(bool) & (Y < 200)
save('knight', a, [(250, sky), (245, body)])

# --- Cat ----------------------------------------------------------------
a = load('cat')
win = poly([(138, 0), (505, 0), (505, 213), (138, 213)])
cat = poly([(146, 243), (142, 222), (150, 202), (170, 186), (200, 178), (235, 182), (248, 182), (252, 168), (262, 180), (266, 184), (300, 186), (290, 204), (288, 224), (270, 238), (210, 240), (190, 248)])
steam = box(415, 178, 34, 42)
cool = (a[..., 2].astype(int) - a[..., 0] > 8) & win & ~cat
warmlights = (a[..., 0] > 110) & (a[..., 2] > 50) & win & (Y > 130) & (Y < 180) & ~cat & ((X < 410) & (X > 146)) & ~box(228, 100, 12, 90) & ~box(300, 100, 30, 120)
a = despeckle(a, cool, 7, 7); a = despeckle(a, cool, 9, 8)
pane = steam & (X > 421) & (X < 446) & (Y < 211)
a[177:212, 420:447] = a[177:212, 447:474][:, ::-1]     # the steam is drawn live; mirror the clean glass over it
cool = (a[..., 2].astype(int) - a[..., 0] > 8) & win & ~cat
glass = np.zeros((360, 640), bool)
for x0, x1 in ((138, 220), (228, 309), (331, 411), (420, 500)):
    for y0, y1 in ((0, 89), (97, 213)): glass |= box(x0, y0, x1 - x0, y1 - y0)
lamp = poly([(431, 156), (444, 138), (462, 124), (470, 114), (482, 116), (490, 130), (506, 150), (506, 213), (488, 213), (500, 156), (486, 140), (488, 170), (480, 182)])
plant = ~cool & (X < 182) & (Y < 175) & (a[..., 1] + 6 >= a[..., 2])
save('cat', a, [(250, glass & ~cat & ~lamp & ~plant), (245, cat)])

# --- Station ------------------------------------------------------------
a = load('station')
a = despeckle(a, ~poly([(366, 150), (640, 60), (640, 340), (366, 235)]) & ~box(340, 60, 40, 20), 3, 16)
# The vending machine and plastic bin become a wooden parcel locker and a barrel
for m, c in ((poly([(221, 167), (243, 165), (244, 231), (222, 231)]), (.74, .74, .76)), (box(217, 197, 18, 34), (.72, .72, .74))):
    a[m] = clamp(np.repeat(lum(a)[m][:, None], 3, 1) * np.array(c) * .85 + 6)
train = poly([(366, 150), (380, 143), (425, 131), (430, 122), (452, 121), (468, 113), (478, 106), (530, 96), (556, 92), (577, 84), (579, 72), (606, 67), (630, 68), (640, 73), (640, 333), (600, 318), (520, 286), (440, 254), (404, 240), (366, 226)])
t = a.copy()
al = (train * 255).astype('uint8')
Image.fromarray(np.dstack([t, al])).crop((360, 60, 640, 340)).save(OUT+'train.png', optimize=True)
# What the train was hiding: hills, snowfield, one more pair of rails
VX, VY = 255, 185
im = Image.fromarray(a); d = ImageDraw.Draw(im)
bg = np.zeros_like(a)
skyc = np.median(a[30:60, 560:636].reshape(-1, 3), 0)
bg[:] = clamp(skyc)
def ridge(base, amp, col, seed):
    r = np.random.default_rng(seed); x = np.arange(640)
    y = base + sum(amp / k * np.sin(x * k / 61 + r.uniform(0, 6)) for k in (1, 2, 3.7, 7))
    y += r.uniform(-1.4, 1.4, 640)
    bg[Y > y[None, :]] = col
ridge(150, 9, (43, 62, 84), 3); ridge(168, 6, (32, 48, 66), 5)
snow = Y > 188 + (X - 366) * .012
bg[snow] = (92, 116, 140)
s2 = snow & (np.sin(X * .06 + Y * .5) + np.sin(X * .021 - Y * .23) > .7); bg[s2] = (112, 138, 160)
slope = (Y - VY) / np.maximum(X - VX, 1)
bed = snow & (slope > .16); bg[bed] = (58, 74, 94)
bg[bed & (rng.random((360, 640)) > .86)] = (84, 106, 128)
dep = 1 / np.maximum(Y - VY, 1)
bg[bed & (slope < .36) & (slope > .19) & ((dep * 330) % 1 < .42) & (Y > 200)] = (42, 50, 62)
for s, w in ((.215, .010), (.335, .012)):
    bg[bed & (abs(slope - s) < w)] = (30, 36, 48); bg[bed & (abs(slope - s + w * .7) < w * .35)] = (148, 166, 182)
bg[slope > .372] = (24, 30, 42)
# Firs borrowed from the other side of the line
fir = a[132:192, 12:50].copy(); fy, fx = np.mgrid[0:60, 0:38]
fm = (abs(fx - 18) < 2 + fy * .33) & (fy > 4)
fm = fm.astype('uint8')
for x, k, flip in ((372, .62, 0), (398, .8, 1), (438, .6, 0), (470, 1.0, 1), (505, .7, 0), (548, 1.15, 0), (596, .85, 1)):
    g, h = int(38 * k), int(60 * k)
    f_, m_ = cv2.resize(fir, (g, h), interpolation=cv2.INTER_AREA), cv2.resize(fm, (g, h), interpolation=cv2.INTER_NEAREST) > 0
    if flip: f_, m_ = f_[:, ::-1], m_[:, ::-1]
    y0 = 191 - h; g = min(g, 640 - x); bg[y0:y0 + h, x:x + g][m_[:, :g]] = f_[:, :g][m_[:, :g]]
train = cv2.dilate(train.astype('uint8'), np.ones((9, 5))) > 0; train &= (X > 362) & ((Y - VY) < .43 * (X - VX) + 6)
a[train] = bg[train]
im = Image.fromarray(a); d = ImageDraw.Draw(im)
# Somebody's suitcase, left by the bench
d.rectangle((236, 268, 268, 292), fill=(44, 26, 22)); d.rectangle((237, 269, 267, 291), fill=(98, 58, 40)); d.rectangle((237, 269, 267, 271), fill=(140, 92, 62))
d.rectangle((243, 269, 246, 291), fill=(74, 42, 30)); d.rectangle((258, 269, 261, 291), fill=(74, 42, 30)); d.rectangle((248, 264, 256, 267), outline=(44, 26, 22))
d.rectangle((250, 274, 253, 277), fill=(222, 178, 92)); d.rectangle((234, 293, 272, 294), fill=(34, 44, 58))
a = np.asarray(im).copy()
roof = poly([(0, 0), (500, 0), (470, 14), (356, 104), (352, 122), (228, 140), (205, 140), (0, 38)])
out = ~roof & (Y < 186) & ~box(202, 100, 32, 90) & ~poly([(184, 146), (220, 141), (272, 141), (272, 153), (256, 160), (196, 160)]) & ~box(217, 160, 40, 30)
save('station', a, [(250, out)])

# --- City: tools/source/city.webp, kept at its own size (1344x756, 2.1 px per unit)
# The painted rain is removed so that real rain can fall; the train and the van are lifted out.
a = np.asarray(Image.open(sys.path[0] + '/source/city.webp').convert('RGB')).copy()
U = 2.1
Yc, Xc = np.mgrid[0:756, 0:1344] / U
def polyc(*ps):
    m = Image.new('L', (1344, 756)); d = ImageDraw.Draw(m)
    for p in ps: d.polygon([(x * U, y * U) for x, y in p], fill=255)
    return np.asarray(m) > 0
def boxc(x, y, w, h): return (Xc >= x) & (Xc < x + w) & (Yc >= y) & (Yc < y + h)
def streaks(a, width, slack):
    """Thin, upright, colourless marks brighter than what lies beside them."""
    op = np.dstack([cv2.morphologyEx(a[..., c], cv2.MORPH_OPEN, np.ones((1, width), 'uint8')) for c in range(3)]).astype(int)
    d = a.astype(int) - op; grey = np.minimum(d[..., 1], d[..., 2])
    m = ((grey > 9) & (d[..., 0] < grey * 1.7 + 6)).astype('uint8')
    n, lab, st, _ = cv2.connectedComponentsWithStats(m, connectivity=8)
    w, h = st[:, 2], st[:, 3]; ok = (w <= slack) & (h >= 2) & (h <= 70) & (h >= w * .8); ok[0] = False
    return ok[lab]
keep = boxc(86, 108, 27, 100) | boxc(4, 222, 72, 21) | boxc(586, 206, 54, 70) | boxc(238, 243, 28, 14) | boxc(216, 181, 104, 25)
towers = polyc([(88, 14), (128, 14), (128, 200), (88, 200)], [(196, 24), (260, 24), (260, 200), (196, 200)], [(316, 6), (402, 6), (402, 200), (316, 200)], [(450, 18), (500, 18), (500, 200), (450, 200)], [(515, 74), (566, 74), (566, 200), (515, 200)], [(0, 16), (80, 16), (80, 360), (0, 360)], [(592, 70), (640, 70), (640, 360), (592, 360)])
for width, slack, where in ((9, 5, ~keep), (9, 12, ~keep & ~towers & (Yc < 158)), (15, 16, ~keep & ~towers & (Yc < 158))):
    m = cv2.dilate((streaks(a, width, slack) & where).astype('uint8'), np.ones((3, 3), 'uint8'))
    a = cv2.inpaint(a, m * 255, 3, cv2.INPAINT_TELEA)

def cut(n, m, x, y, w, h):
    r = np.dstack([a * m[..., None], m * np.uint8(255)])[y:y + h, x:x + w]
    Image.fromarray(r).save(OUT + n + '.png', optimize=True)
train = polyc([(215.5, 191), (219, 184.5), (225, 181.6), (228, 181.3), (315, 194.6), (318.5, 204.5), (300, 203), (216, 193.4)])
van = polyc([(229.5, 259), (231.5, 257), (231.5, 240), (233, 238.8), (276, 238.4), (292, 242.6), (296, 243.5), (305, 258), (306.5, 261), (306.5, 274), (300, 275.2), (232, 275.2), (229.5, 270)])
cut('city_train', train, 440, 370, 240, 70); cut('city_van', van, 470, 490, 190, 96)
b = a.copy()
m = cv2.dilate(train.astype('uint8'), np.ones((9, 9))) > 0
ys, xs = np.nonzero(m); b[ys, xs] = a[ys - 25, xs - 216]           # the same viaduct, one span to the left
m = (cv2.dilate(van.astype('uint8'), np.ones((9, 9))) > 0) & (Yc < 275.3) | boxc(218, 236, 14, 39.3) | polyc([(304, 256), (329, 261.5), (343, 264), (343, 275), (304, 275)])
ys, xs = np.nonzero(m); x0, w = 330, 138                           # clean bridge and skyline left of the van
def blend(b, src, m, r, where):
    """Lays src over b inside m, fading out over r pixels."""
    f = cv2.GaussianBlur(cv2.dilate(m.astype('float32'), np.ones((r, r))), (0, 0), r / 3.)
    f = (np.maximum(f, m) * where)[..., None]
    return clamp(b * (1 - f) + src * f)
xx = np.arange(1344); k = (xx - x0) % (2 * w)
b = blend(b, a[:, x0 + np.where(k < w, k, 2 * w - 1 - k)], m, 17, (Xc > 160) & (Xc < 326) & (Yc < 275.3) | m)
b = blend(b, np.roll(a, 157, 1), boxc(256, 236, 16, 14), 11, 1)       # foot of the pillar the van was hiding
a = b
# 240: stays in front of anything that moves   245: the three people
lumc = a.astype(int) @ np.array([3, 6, 1]) // 10
antenna = boxc(120, 222, 38, 56) & (lumc < 40)
signs = boxc(86.5, 110, 23, 49) | boxc(86.5, 163.5, 23, 43)
pagoda = polyc([(402, 160), (407, 160), (411, 179), (459, 199), (459, 202), (441, 204), (441, 212), (484, 224), (484, 238), (327, 238), (327, 224), (368, 212), (368, 204), (350, 202), (350, 197), (397, 179)])
people = boxc(386, 246, 56, 15) & (lumc < 46)
al = np.full((756, 1344), 255, 'uint8')
al[pagoda | antenna | signs | (Xc < 84) | (Xc > 508)] = 240; al[people] = 245
Image.fromarray(np.dstack([a, al])).save(OUT + 'city.png', optimize=True)

# --- Palettes: every scene snaps to a few dozen colours, picked from its own night and dawn
def palette(n, layers, extra, k=40):
    p = np.asarray(Image.open(OUT + n + '.png')).astype(float); al = p[..., 3]; p = p[..., :3]; al = al.astype(int)
    out = (al == 250) | (al == 240); rows = []
    for (im_, ia), (om, oa) in layers:
        q = np.where(out[..., None], p * om + oa, p * im_ + ia); rows.append(np.clip(q[::2, ::2], 0, 255).reshape(-1, 3))
    d = np.concatenate(rows).astype('float32')
    lab = cv2.cvtColor((d / 255).reshape(1, -1, 3).astype('float32'), cv2.COLOR_RGB2LAB)[0]
    cv2.setRNGSeed(5)
    _, _, c = cv2.kmeans(lab, k, None, (3, 30, .5), 2, cv2.KMEANS_PP_CENTERS)
    c = cv2.cvtColor(c.reshape(1, -1, 3), cv2.COLOR_LAB2RGB)[0]
    c = sorted({'0x%02x%02x%02x' % tuple(int(round(v * 255)) for v in np.clip(q, 0, 1)) for q in c} | set(extra))
    return 'pub const %s: &[u32] = &[%s];\n' % (n.upper(), ', '.join(c))
A = lambda *v: np.array(v, float)
Z = A(0, 0, 0)
FLAME = ['0xc33f22', '0xef7a29', '0xfbbd4a', '0xfff3bd']
with open(OUT + '../src/temalar/palettes.rs', 'w') as f:
    f.write('//! Generated by tools/plates.py.\n')
    f.write(palette('knight', [((A(1, 1, 1), Z), (A(1, 1, 1), Z)), ((A(.72, .74, .85), Z), (A(1.3, 1.1, 1.1), A(20, 6, 8))), ((A(1.2, 1.15, 1.1), A(4, 5, 6)), (A(2.0, 1.35, 1.1), A(104, 60, 48)))], FLAME + ['0xf6efd8', '0x5fd8f0', '0xb8f4ff', '0x9a7cff']))
    f.write(palette('cat', [((A(1, 1, 1), Z), (A(1, 1, 1), Z)), ((A(.9, .9, 1), Z), (A(1.3, 1.1, 1.1), A(20, 6, 8))), ((A(1.15, 1.12, 1.1), A(4, 5, 6)), (A(1.5, 1.3, 1.15), A(92, 64, 60)))], ['0xffd98a', '0xe8a33a', '0xf07a8a', '0xdfe8ee', '0x8fb4d8']))
    f.write(palette('station', [((A(1, 1, 1), Z), (A(1, 1, 1), Z)), ((A(1.1, 1, 1), Z), (A(1.25, 1.05, 1.05), A(16, 4, 6))), ((A(1.35, 1.25, 1.12), A(8, 8, 8)), (A(1.5, 1.2, 1.1), A(88, 56, 52)))], ['0xad4a44', '0x83383c', '0xd2706a', '0xc7a987', '0xf3d9a0', '0xffe9b0', '0xffb95a', '0xf4f7f8', '0xe04a38', '0x2a1a18'], 38))
