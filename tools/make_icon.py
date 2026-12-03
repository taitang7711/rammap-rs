import io, os
from PIL import Image, ImageDraw

OUT = r"G:\Code\NghienCuu\RAMMap-RE-Analysis\rammap-rs\assets"
os.makedirs(OUT, exist_ok=True)

INK_TOP = (28, 35, 46)
INK_BOT = (12, 15, 21)
EDGE    = (60, 71, 87)
AMBER   = (241, 181, 92)
BLUE    = (113, 160, 233)
CORAL   = (227, 113, 93)

def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

def render(size):
    S = size * 4
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    inset = round(S * 0.030)
    radius = round(S * 0.230)
    grad = Image.new("RGB", (1, S), INK_TOP)
    gp = grad.load()
    for y in range(S):
        gp[0, y] = lerp(INK_TOP, INK_BOT, min(1.0, (y / max(1, S - 1)) * 1.06))
    grad = grad.resize((S, S))
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (inset, inset, S - inset - 1, S - inset - 1), radius=radius, fill=255)
    img.paste(grad, (0, 0), mask)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((inset, inset, S - inset - 1, S - inset - 1),
                        radius=radius, outline=EDGE, width=max(1, round(S / 200)))

    if size <= 20:
        specs = [(0.19, 0.60, AMBER), (0.19, 0.42, BLUE)]
        bh = 0.285 * S
        gap = 0.115 * S
    elif size <= 24:
        specs = [(0.19, 0.62, AMBER), (0.19, 0.45, BLUE), (0.19, 0.28, CORAL)]
        bh = 0.215 * S
        gap = 0.090 * S
    else:
        specs = [(0.19, 0.62, AMBER), (0.19, 0.45, BLUE), (0.19, 0.28, CORAL)]
        bh = 0.150 * S
        gap = 0.060 * S
    total = len(specs) * bh + (len(specs) - 1) * gap
    y = (S - total) / 2
    for left, width, color in specs:
        x0 = left * S
        d.rounded_rectangle((x0, y, x0 + width * S, y + bh), radius=bh / 2, fill=color + (255,))
        y += bh + gap
    return img.resize((size, size), Image.LANCZOS)

def bmp_entry(img):
    size = img.size[0]
    px = img.load()
    xor = bytearray()
    for y in range(size - 1, -1, -1):
        for x in range(size):
            r, g, b, a = px[x, y]
            xor += bytes((b, g, r, a))
    stride = ((size + 31) // 32) * 4
    andmask = bytearray(stride * size)
    hdr = bytearray(40)
    hdr[0:4] = (40).to_bytes(4, "little")
    hdr[4:8] = size.to_bytes(4, "little")
    hdr[8:12] = (size * 2).to_bytes(4, "little")
    hdr[12:14] = (1).to_bytes(2, "little")
    hdr[14:16] = (32).to_bytes(2, "little")
    hdr[20:24] = (len(xor) + len(andmask)).to_bytes(4, "little")
    return bytes(hdr) + bytes(xor) + bytes(andmask)

def build_ico(sizes):
    images = {s: render(s) for s in sizes}
    n = len(sizes)
    header = bytearray(6 + 16 * n)
    header[2:4] = (1).to_bytes(2, "little")
    header[4:6] = n.to_bytes(2, "little")
    offset = len(header)
    blobs = []
    for i, s in enumerate(sorted(sizes)):
        img = images[s]
        if s >= 256:
            buf = io.BytesIO(); img.save(buf, "PNG"); data = buf.getvalue()
        else:
            data = bmp_entry(img)
        e = 6 + 16 * i
        header[e] = 0 if s >= 256 else s
        header[e + 1] = 0 if s >= 256 else s
        header[e + 4: e + 6] = (1).to_bytes(2, "little")
        header[e + 6: e + 8] = (32).to_bytes(2, "little")
        header[e + 8: e + 12] = len(data).to_bytes(4, "little")
        header[e + 12: e + 16] = offset.to_bytes(4, "little")
        offset += len(data)
        blobs.append(data)
    return bytes(header) + b"".join(blobs)

sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
ico = build_ico(sizes)
open(os.path.join(OUT, "rammap.ico"), "wb").write(ico)
render(256).save(os.path.join(OUT, "icon-256.png"))

# preview: hero, size ladder, pixel zooms
W, H = 900, 380
sheet = Image.new("RGB", (W, H), (240, 241, 243))
d = ImageDraw.Draw(sheet)
d.rectangle((0, 0, W, 250), fill=(17, 20, 26))
big = render(192)
sheet.paste(big, (36, 30), big)
x = 300
for s in [64, 48, 40, 32, 24, 20, 16]:
    ic = render(s)
    sheet.paste(ic, (x, 30 + (192 - s) // 2), ic)
    x += s + 26
z16 = render(16).resize((160, 160), Image.NEAREST)
sheet.paste(z16, (36, 268))
z32 = render(32).resize((160, 160), Image.NEAREST)
sheet.paste(z32, (300, 268))
z48 = render(48).resize((160, 160), Image.NEAREST)
sheet.paste(z48, (536, 268))
d.text((660, 300), "16 / 32 / 48 px at integer zoom", fill=(60, 66, 78))
d.text((660, 318), "rammap.ico  %d bytes" % len(ico), fill=(60, 66, 78))
d.text((660, 336), "frames 16-256, BMP + PNG256", fill=(60, 66, 78))
sheet.save(os.path.join(OUT, "icon-preview.png"))

probe = Image.open(os.path.join(OUT, "rammap.ico"))
print("frames:", sorted(probe.info.get("sizes", [])), "bytes:", len(ico))
