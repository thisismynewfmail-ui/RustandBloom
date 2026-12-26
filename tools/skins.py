"""Draws the three sample player skins that come with the game.

    python3 tools/skins.py

They are ordinary 64x64 skins, so they double as a template: any skin in the same layout
can be dropped into the game's own `skins` folder and worn.
"""
import os
import random
from PIL import Image

OUT = os.path.join(os.path.dirname(__file__), "..", "godot", "assets", "skins")


def rgb(h):
    return (h >> 16 & 255, h >> 8 & 255, h & 255)


class Skin:
    def __init__(self, name, slim, seed):
        self.im = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
        self.name, self.slim, self.r = name, slim, random.Random(seed)

    def box(self, x, y, w, h, c, wob=9):
        """A patch of cloth, hair or skin: never quite flat."""
        c = rgb(c)
        for j in range(y, y + h):
            for i in range(x, x + w):
                k = self.r.randint(-wob, wob) - (j - y) * (wob // 4)
                self.im.putpixel((i, j), tuple(max(0, min(255, v + k)) for v in c) + (255,))

    def dot(self, x, y, c):
        self.im.putpixel((x, y), rgb(c) + (255,))

    def limb(self, x, y, w, c, rows=(0, 12), wob=9, ends=True):
        """All four sides of an arm, a leg or a body between two rows."""
        d = 4
        self.box(x, y + d + rows[0], 2 * d + 2 * w, rows[1] - rows[0], c, wob)
        if ends and rows[0] == 0:
            self.box(x + d, y, w, d, c, wob)
        if ends and rows[1] == 12:
            self.box(x + d + w, y, w, d, c, wob)

    def head(self, skin, hair, eye, fringe, white=0xF6F4F2):
        self.box(0, 8, 32, 8, hair, 12)
        self.box(8, 0, 8, 8, hair, 12)
        self.box(16, 0, 8, 8, skin, 5)
        self.box(8, 8, 8, 8, skin, 4)
        for x in range(8):
            for y in range(fringe[x]):
                self.box(8 + x, 8 + y, 1, 1, hair, 12)
        for x in (1, 5):
            self.dot(8 + x + (x == 1) * 0, 12, white)
            self.dot(8 + x + 1, 12, eye)
        self.dot(9, 11, 0x2A1E24)
        self.dot(10, 11, 0x2A1E24)
        self.dot(13, 11, 0x2A1E24)
        self.dot(14, 11, 0x2A1E24)
        self.dot(11, 14, 0xC87F76)
        self.dot(12, 14, 0xC87F76)

    def fringe_over(self, hair, drop):
        """Hair standing off the head on the outer layer."""
        self.box(40, 0, 8, 8, hair, 12)
        for f, x0 in enumerate((32, 40, 48, 56)):
            for x in range(8):
                n = drop[f][x % len(drop[f])]
                if n:
                    self.box(x0 + x, 8, 1, n, hair, 12)

    def arms(self, c, rows=(0, 12), over=False, wob=9):
        w = 3 if self.slim else 4
        for (x, y) in ((40, 32), (48, 48)) if over else ((40, 16), (32, 48)):
            self.limb(x, y, w, c, rows, wob)

    def legs(self, c, rows=(0, 12), over=False, wob=9):
        for (x, y) in ((0, 32), (0, 48)) if over else ((0, 16), (16, 48)):
            self.limb(x, y, 4, c, rows, wob)

    def body(self, c, rows=(0, 12), over=False, wob=9):
        self.limb(16, 32 if over else 16, 8, c, rows, wob)

    def save(self):
        os.makedirs(OUT, exist_ok=True)
        self.im.save(os.path.join(OUT, self.name + ".png"))


def moth():
    s = Skin("moth", True, 3)
    skin, hair = 0xF0D2C2, 0xB79BD6
    s.head(skin, hair, 0x7A54C8, (4, 3, 2, 1, 1, 2, 3, 5))
    s.fringe_over(hair, ((6, 7, 5, 8), (5, 2, 0, 0, 0, 0, 3, 6), (8, 6, 7, 5), (8, 7, 8, 6)))
    s.arms(skin, wob=4)
    s.body(0x2C2A34)
    for y in range(1, 12, 3):
        s.limb(16, 16, 8, 0xD9D3E2, (y, y + 1), 5, False)
    for y in range(0, 9, 2):
        s.arms(0x2C2A34 if y % 4 == 0 else 0xD9D3E2, (y, y + 1), True, 5)
    s.body(0x6A5A8E, (0, 3), True)
    s.legs(0x3A3550)
    s.legs(0x1E1C26, (9, 12))
    s.legs(0x8E7CB8, (8, 9), True, 5)
    s.save()


def stoker():
    s = Skin("stoker", False, 5)
    skin, hair = 0xE6C2AC, 0x4A2E22
    s.head(skin, hair, 0x4C8A6A, (2, 2, 1, 1, 1, 1, 2, 2))
    s.fringe_over(0xB86A2E, ((3, 3), (3, 3), (3, 3), (3, 3)))
    s.box(40, 9, 8, 1, 0x2A2A30, 3)
    s.dot(42, 9, 0x8FD0E0)
    s.dot(45, 9, 0x8FD0E0)
    s.arms(skin, wob=4)
    s.arms(0xCDBFA4, (0, 6))
    s.arms(0x3A2C24, (9, 12))
    s.body(0xCDBFA4)
    s.body(0x3E4A5C, (4, 12))
    for x in (21, 26):
        s.box(x, 20, 1, 4, 0x3E4A5C, 4)
        s.box(x + 12, 20, 1, 4, 0x3E4A5C, 4)
    s.body(0x7A4A26, (9, 10), True, 6)
    s.box(23, 45, 2, 1, 0xD8B04A, 4)
    s.legs(0x3E4A5C)
    s.legs(0x2A211C, (8, 12))
    s.legs(0x5A3A24, (8, 9), True, 5)
    s.save()


def lantern():
    s = Skin("lantern", True, 9)
    skin, hair = 0xF4DACA, 0xD8562E
    s.head(skin, hair, 0x2F8F8A, (5, 4, 3, 2, 1, 1, 2, 4))
    s.fringe_over(hair, ((8, 7, 8, 8), (6, 4, 2, 0, 0, 0, 2, 5), (7, 8, 8, 7), (8, 8, 7, 8)))
    s.arms(skin, wob=4)
    s.arms(0xE8C33A, (0, 4))
    s.body(0xE8C33A)
    s.body(0x2E6A66, (7, 12))
    s.body(0x20504E, (0, 9), True)
    for x in (22, 23, 24, 25):
        for y in range(36, 45):
            s.im.putpixel((x, y), (0, 0, 0, 0))
    s.arms(0x20504E, (0, 9), True)
    s.arms(0xF2E2A0, (9, 10), True, 4)
    s.legs(0x2E6A66)
    s.legs(skin, (5, 8), wob=4)
    s.legs(0xF2E2A0, (8, 9), wob=4)
    s.legs(0x7A3A22, (9, 12))
    s.save()


for f in (moth, stoker, lantern):
    f()
