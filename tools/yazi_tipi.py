"""Pixel Operator (CC0) Pixel Operator Mono ve Alagard (Hewett Tsoi) yazı tiplerini assets/yazi.bin dosyasına çevirir.
Kullanım: python3 tools/yazi_tipi.py PixelOperator.ttf PixelOperator-Bold.ttf alagard.ttf PixelOperatorMono.ttf assets/yazi.bin
Biçim: her harf 37 bayt = yazı tipi u8, kod u16, genişlik u16, 16 satır u16 (en soldaki piksel en üst bit)."""
import sys, struct
from PIL import Image, ImageDraw, ImageFont
KARAKTER = [chr(c) for c in range(32, 127)] + list("ğüşıöçĞÜŞİÖÇâîûÂÎÛ’“”…")
def ciz(f, k):
    im = Image.new("1", (16, 16)); d = ImageDraw.Draw(im); d.fontmode = "1"
    d.text((0, 0), k, font=f, fill=1)
    return {(x, y) for x in range(16) for y in range(16) if im.getpixel((x, y))}

def harf(f, k):
    """Yazı tipinde olmayan Türkçe harfleri kendi parçalarından kurar."""
    p = ciz(f, k)
    if k not in "ğĞşŞİ" or p != ciz(f, "\uffff"):
        return p, round(f.getlength(k))
    temel = {"ğ": "g", "Ğ": "G", "ş": "s", "Ş": "S", "İ": "I"}[k]
    p = ciz(f, temel)
    sol, sag = min(x for x, _ in p), max(x for x, _ in p)
    orta, ust = (sol + sag) // 2, min(y for _, y in p)
    if k in "şŞ":
        c, ced = ciz(f, "c"), ciz(f, "ç")
        kuyruk = ced - c
        kay = (sol + sag) // 2 - (min(x for x, _ in c) + max(x for x, _ in c)) // 2
        p |= {(x + kay, y) for x, y in kuyruk}
    elif k in "ğĞ":
        p |= {(sol + 1, ust - 3), (sag - 1, ust - 3)} | {(x, ust - 2) for x in range(sol + 2, sag - 1)}
    else:
        nokta = {q for q in ciz(f, "i") if q not in ciz(f, "ı")}
        g = max(x for x, _ in nokta) - min(x for x, _ in nokta) + 1
        p |= {(x, ust - 2) for x in range((sol + sag + 1 - g) // 2, (sol + sag + 1 - g) // 2 + g)}
    return p, round(f.getlength(temel))

def gotik(f, k):
    """Alagard'da hiç aksanlı harf yok; hepsi burada kurulur. İki satır aşağı kayar ki aksanlar sığsın."""
    temel = {"ç": "c", "Ç": "C", "ş": "s", "Ş": "S", "ğ": "g", "Ğ": "G", "ö": "o", "Ö": "O", "ü": "u", "Ü": "U",
             "ı": "i", "İ": "I", "â": "a", "î": "i", "û": "u", "Â": "A", "Î": "I", "Û": "U",
             "’": "'", "“": '"', "”": '"', "…": "."}.get(k, k)
    p = ciz(f, temel)
    gen = round(f.getlength(temel))
    if k == "…":
        return {(x + i * 3, y + 2) for x, y in p for i in range(3)}, 10
    if k == "ı":
        ust = min(y for _, y in ciz(f, "n"))
        p = {(x, y) for x, y in p if y >= ust}
    if k == temel or k in "ı’“”":
        return {(x, y + 2) for x, y in p}, gen
    sol, sag = min(x for x, _ in p), max(x for x, _ in p)
    ust, alt, o = min(y for _, y in p), max(y for _, y in p), (sol + sag) // 2
    if k in "çÇşŞ":
        p |= {(o, alt + 1), (o + 1, alt + 2), (o, alt + 3), (o - 1, alt + 3)}
    elif k in "ğĞ":
        p |= {(o - 2, ust - 3), (o + 2, ust - 3), (o - 1, ust - 2), (o, ust - 2), (o + 1, ust - 2)}
    elif k in "öÖüÜ":
        p |= {(o + d, ust - e) for d in (-2, -1, 1, 2) for e in (2, 3) if (abs(d) == 2) == (e == 3) or k in "öü" or e == 2}
    elif k == "İ":
        p |= {(o, ust - 2), (o + 1, ust - 2)}
    else:
        p |= {(o - 1, ust - 2), (o, ust - 3), (o + 1, ust - 2)}
    return {(x, y + 2) for x, y in p}, gen

cikti = b""
for kalin, yol in enumerate(sys.argv[1:5]):
    f = ImageFont.truetype(yol, 16)
    for k in KARAKTER:
        p, gen = (gotik if kalin == 2 else harf)(f, k)
        cikti += struct.pack("<BHH", kalin, ord(k), gen)
        for y in range(16):
            cikti += struct.pack("<H", sum(1 << (15 - x) for x in range(16) if (x, y) in p) & 0xFFFF)
open(sys.argv[5], "wb").write(cikti)
