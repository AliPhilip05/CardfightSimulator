"""Render the 30-second scripted Cardfight Simulator promo with Pillow and FFmpeg."""
from functools import lru_cache
from io import BytesIO
from pathlib import Path
import math
import random
import subprocess
import tempfile
import wave

import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageOps

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ASSETS = ROOT / "assets"
W, H, FPS = 1280, 720, 30
PINK, BLUE, WHITE = "#ff7899", "#48e9ff", "#f5f9ff"
AF = ("BT11_049", "BT11_047", "BT11_025", "BT11_001", "BT13_001")
NG = ("BT10_092", "BT13_026", "BT10_040", "BT10_008", "BT13_003")
FRONT_AF = ("BT11_023", "BT11_024")
FRONT_NG = ("BT10_040", "BT13_012")
KEYS = (0, 2.25, 3.05, 3.85, 4.65, 5.5, 7.3, 9.15, 11.75, 14.6,
        17.25, 19.45, 21.20, 23.45, 25.45, 27.15)
RNG = random.Random(37)
SPARKS = [(RNG.random(), RNG.random(), RNG.randrange(1, 4)) for _ in range(74)]


@lru_cache(maxsize=None)
def load(path):
    return Image.open(path).convert("RGBA")


@lru_cache(maxsize=192)
def fit(path, width, height, crop=False):
    source = load(path)
    if crop:
        return ImageOps.fit(source, (width, height), Image.Resampling.LANCZOS)
    return source.resize((width, height), Image.Resampling.LANCZOS)


@lru_cache(maxsize=None)
def font(size, display=True):
    family = "BarlowCondensed-Bold" if display else "Rajdhani-SemiBold"
    return ImageFont.truetype(str(ASSETS / "fonts" / (family + ".ttf")), size)


def label(im, xy, value, size, color=WHITE, anchor="lm", display=True, stroke=0):
    ImageDraw.Draw(im).text(xy, value, font=font(size, display), fill=color,
                            anchor=anchor, stroke_width=stroke, stroke_fill="#101022")


def card_path(card_id):
    return ASSETS / "card_images" / (card_id + "EN.png")


def place(im, asset, xy, size, crop=False):
    im.alpha_composite(fit(asset, *size, crop), xy)


def draw_card(im, card_id, x, y, h, color, sideways=False, locked=False):
    w = round(h * .714)
    path = ASSETS / "tabletop/kai-sleeve.png" if locked else card_path(card_id)
    tile = fit(path, w, h)
    if sideways:
        tile = tile.transpose(Image.Transpose.ROTATE_90)
        w, h = tile.size
    x, y = round(x - w / 2), round(y - h / 2)
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((x-3, y-3, x+w+2, y+h+2), 5, fill="#101423",
                        outline=color, width=2)
    im.alpha_composite(tile, (x, y))


def background():
    y, x = np.mgrid[:H, :W]
    mid = np.exp(-(((x - 640) / 580) ** 2 + ((y - 340) / 375) ** 2))
    warm = np.exp(-(((x - 140) / 470) ** 2 + ((y - 650) / 480) ** 2))
    cold = np.exp(-(((x - 1120) / 510) ** 2 + ((y - 120) / 460) ** 2))
    rgb = np.stack((9 + 19*mid + 31*warm, 12 + 24*mid + 33*cold,
                    26 + 46*mid + 22*cold + 12*warm), axis=2)
    im = Image.fromarray(rgb.astype("uint8")).convert("RGBA")
    d = ImageDraw.Draw(im)
    for k in range(-19, 24):
        d.line((k * 63, H, k * 63 + 485, 0), fill="#252942", width=1)
    for k in range(13):
        y = k * 60
        d.line((0, y, W, y), fill="#212b44")
    return im


BACK = background()


def sparks(im, t, color):
    d = ImageDraw.Draw(im)
    for x, y, r in SPARKS:
        x = (x * W + t * (35 + r * 24)) % W
        y = (y * H - t * (12 + r * 14)) % H
        d.line((x, y, x-5*r, y+2*r), fill=color if r == 3 else "#536083", width=r)


def footer(im, details, color):
    d = ImageDraw.Draw(im)
    d.polygon([(0, 624), (770, 624), (806, 659), (1280, 659), (1280, 720),
               (0, 720)], fill="#0b1021")
    d.line((0, 624, 770, 624, 806, 659, W, 659), fill=color, width=3)
    label(im, (49, 673), details, 29, display=False)
    label(im, (1230, 686), "CARDFIGHT SIMULATOR", 22, WHITE, "rm")


def heading(im, tag, title, color):
    label(im, (53, 105), tag, 26, color, display=False)
    label(im, (49, 180), title, 94, stroke=2)


def rings(im, center, time, color):
    d = ImageDraw.Draw(im)
    x, y = center
    for i in range(4):
        radius = 53 + i * 29 + (time * 45) % 29
        box = (x-radius, y-radius, x+radius, y+radius)
        a = (time * (95 if i % 2 else -65) + i * 53) % 360
        for offset in (0, 120, 240):
            d.arc(box, a+offset, a+offset+83, fill=color, width=2 + i % 2)


def cinematic(t, elapsed, side, tag, title, names, detail, old, new, power):
    im = BACK.copy()
    color = PINK if side == "af" else BLUE
    d = ImageDraw.Draw(im)
    d.polygon([(593, 0), (W, 0), (W, H), (450, H)], fill="#381b38" if side == "af" else "#12334d")
    for i in range(7):
        x = 588 + i * 13
        d.line((x, 0, x-145, H), fill=color if i == 0 else "#4d4c63", width=2)
    sparks(im, t, color)
    rings(im, (935, 340), elapsed, color)
    heading(im, tag, title, color)
    for i, name in enumerate(names):
        label(im, (55, 322 + i*51), name, 48)
    label(im, (55, 527), power, 76, color, stroke=2)
    drift = round(62 * math.exp(-elapsed * 9))
    draw_card(im, old, 792 + drift, 356, 248, "#7d7f9b")
    draw_card(im, new, 978 + drift, 337, 360, color)
    footer(im, detail, color)
    return im


def panel(im, top, damage, power):
    color = BLUE if top else PINK
    y = 102 if top else 483
    side = 42 if top else 1028
    d = ImageDraw.Draw(im)
    d.rectangle((side, y, side+210, y+105), fill="#10162a", outline=color, width=2)
    label(im, (side+15, y+23), "KAMUI" if top else "REKKA", 28, color)
    label(im, (side+15, y+59), f"DAMAGE  {damage} / 6", 25, display=False)
    for i in range(6):
        d.rectangle((side+15+i*28, y+80, side+33+i*28, y+89),
                    fill=color if i < damage else "#384158")
    if power:
        label(im, (side+105, y+141), f"{power:,}", 40, color, "mm")


def field(t, phase, af, ng, detail, dmg=(0, 0), action=None, locked=False,
          rear_stand=False, booster_rested=False):
    im = BACK.copy()
    d = ImageDraw.Draw(im)
    d.polygon([(355, 46), (925, 46), (1045, 606), (235, 606)],
              fill="#142538", outline="#6684a6", width=2)
    for y in (95, 196, 337, 453, 575):
        left = 355 - (y-46)*.214
        d.line((left, y, W-left, y), fill="#355072", width=1)
    label(im, (48, 54), phase, 32, WHITE)
    label(im, (1233, 53), "ANGEL FEATHER  /  NOVA GRAPPLER", 23, WHITE, "rm", False)
    late = t >= 7.3
    for top, lineup, color, y, back in (
        (True, FRONT_NG, BLUE, 240, 131), (False, FRONT_AF, PINK, 430, 545)
    ):
        for index, x in enumerate((476, 640, 804)):
            d.ellipse((x-53, y-41, x+53, y+41), outline=color, width=2)
            d.ellipse((x-44, back-30, x+44, back+30), outline="#536981", width=2)
            if late and index != 1:
                rotation = top and index == 0 and ng == NG[4] and not rear_stand
                draw_card(im, lineup[index == 2], x, y, 89, color, sideways=rotation)
                if top and rear_stand:
                    label(im, (x, y-60), "STAND", 22, color, "mm")
            if late and top and index == 0:
                draw_card(im, "BT13_026", x, back, 68, color, sideways=booster_rested)
            if late and index != 1 and not top:
                draw_card(im, "BT13_022" if index == 0 else "BT11_047", x, back, 68,
                          color, locked=locked)
                if locked:
                    label(im, (x, back), "LOCK", 22, WHITE, "mm", stroke=2)
    draw_card(im, ng, 640, 240, 109, BLUE)
    draw_card(im, af, 640, 430, 118, PINK)
    for i in range(dmg[1]):
        draw_card(im, ("BT13_065", "BT13_067", "BT13_063", "BT13_013")[i],
                  75 + i*43, 299, 52, BLUE, sideways=True)
    for i in range(dmg[0]):
        draw_card(im, ("BT11_054", "BT11_053", "BT11_052", "BT11_051")[i],
                  1063 + i*43, 407, 52, PINK, sideways=True)
    panel(im, True, dmg[1], 23000 if ng == NG[4] else None)
    panel(im, False, dmg[0], (28000 if t < 17.25 else 13000) if af == AF[4] else None)
    if action is not None:
        start, end, elapsed, color, word = action
        f = min(1, elapsed * 3.4)
        ex, ey = (start[i] + (end[i]-start[i])*f for i in range(2))
        d.line((*start, ex, ey), fill=color, width=18)
        d.line((*start, ex, ey), fill=WHITE, width=5)
        rings(im, (ex, ey), elapsed, color)
        label(im, (947, 334), word, 49, color, "mm", stroke=3)
    footer(im, detail, BLUE if ng == NG[4] else PINK)
    return im


def anime(elapsed, nova=False):
    if nova:
        source, fighter, unit, color = ("kamui-ride", "KAMUI KATSURAGI",
                                       "Strongest Beast Deity, Ethics Buster Extreme", BLUE)
    else:
        source = ("rekka-ride" if elapsed < 1.05 else
                  "ramiel-placement" if elapsed < 1.8 else "ramiel-reveal")
        fighter, unit, color = "REKKA TATSUNAGI", "Cleanup Celestial, Ramiel “Яeverse”", PINK
    still = HERE / "assets" / (source + ".jpg")
    im = fit(still, W, H, True).copy()
    d = ImageDraw.Draw(im)
    d.polygon([(0, 0), (427, 0), (390, 58), (0, 58)], fill="#0b1021")
    d.line((0, 58, 390, 58), fill=color, width=3)
    label(im, (49, 29), "LINK JOKER  /  EPISODE 145", 23, color, display=False)
    label(im, (49, 598), fighter, 51, WHITE, stroke=3)
    footer(im, unit, color)
    return im


def frame(t):
    index = max(i for i, start in enumerate(KEYS) if start <= t)
    e = t - KEYS[index]
    if index == 0:
        im = BACK.copy()
        sparks(im, t, BLUE)
        rings(im, (640, 350), t, BLUE)
        intro = max(0, 1 - t * 3.7)
        call = max(0, 1 - (t-.22) * 3.7)
        label(im, (640, 277 - round(60*intro)), "STAND UP,", 82, WHITE, "mm", stroke=2)
        if t >= .22:
            label(im, (640, 365 + round(85*call)), "VANGUARD!", 148, WHITE, "mm", stroke=3)
        label(im, (640, 507), "ANGEL FEATHER   VS   NOVA GRAPPLER", 32, BLUE, "mm", False)
    elif index in (1, 2, 3):
        grade = index - 1
        im = field(t, "RIDE PHASE", AF[grade], NG[grade],
                   ("Starting vanguards", "Grade 1 ride", "Grade 2 ride")[grade])
    elif index == 4:
        im = field(t, "BATTLE PHASE", AF[2], NG[2], "Vanguard attack",
                   action=((640, 430), (640, 240), e, PINK, "ATTACK"))
    elif index == 5:
        im = field(t, "RIDE PHASE", AF[3], NG[3], "Grade 3  /  Ramiel and Ethics Buster")
    elif index == 6:
        im = field(t, "LATER IN THE FIGHT", AF[3], NG[3], "Both fighters reach four damage", (4, 4))
    elif index == 7:
        im = anime(e)
    elif index == 8:
        im = cinematic(t, e, "af", "ANGEL FEATHER  /  4 DAMAGE", "BREAK RIDE",
                       ["Cleanup Celestial,", "Ramiel “Яeverse”"],
                       "Swap a damage card with the top card of the deck",
                       AF[3], AF[4], "+10,000")
    elif index == 9:
        im = cinematic(t, e, "af", "ANGEL FEATHER  /  4 DAMAGE", "LIMIT BREAK",
                       ["Cleanup Celestial,", "Ramiel “Яeverse”"],
                       "Lock 2 Celestials  /  Front row gains power",
                       AF[3], AF[4], "+5,000")
    elif index == 10:
        im = field(t, "BATTLE PHASE", AF[4], NG[3], "28,000 power  /  Kamui guards",
                   (4, 4), ((640, 430), (640, 240), e, PINK, "28,000"), locked=True)
    elif index == 11:
        if e < .53:
            im = anime(e, nova=True)
        else:
            im = cinematic(t, e-.53, "ng", "NOVA GRAPPLER  /  4 DAMAGE", "BREAK RIDE",
                           ["Strongest Beast Deity,", "Ethics Buster Extreme"],
                           "Stand the front-row rear-guards on attack",
                           NG[3], NG[4], "+10,000")
    elif index == 12:
        if e < 1.02:
            im = field(t, "BATTLE PHASE", AF[4], NG[4], "Hatred Chaos attacks with Max Beat’s boost",
                       (4, 4), ((476, 240), (640, 430), e, BLUE, "19,000"),
                       booster_rested=True)
        else:
            im = field(t, "BATTLE PHASE", AF[4], NG[4], "Ethics Buster attacks  /  Front row stands",
                       (4, 4), ((640, 240), (640, 430), e-1.02, BLUE, "23,000"),
                       rear_stand=True, booster_rested=True)
    elif index == 13:
        im = cinematic(t, e, "ng", "DRIVE CHECK  /  BEAST DEITY, DESERT GATOR", "LIMIT BREAK",
                       ["Ethics Buster Extreme"], "Reveal a grade 1+ Beast Deity  /  Stand Max Beat",
                       NG[4], "BT13_064", "RE-STAND")
    elif index == 14:
        first = e < .85
        im = field(t, "BATTLE PHASE", AF[4], NG[4], "Max Beat boosts the follow-up attack" if first else "Beast Deity follow-up attack",
                   (4, 4), ((476 if first else 804, 240), (640 if first else 804, 430),
                            e if first else e-.85, BLUE, "19,000" if first else "9,000"),
                   rear_stand=True, booster_rested=True)
    else:
        im = BACK.copy()
        sparks(im, t, PINK)
        rings(im, (640, 346), e, BLUE)
        place(im, ASSETS / "branding/game-logo.png", (399, 150), (481, 245))
        label(im, (640, 417), "CARDFIGHT SIMULATOR", 84, WHITE, "mm", stroke=3)
        label(im, (640, 503), "LIMIT BREAK ERA", 34, BLUE, "mm", False)
        label(im, (640, 650), "FAN PROJECT  /  PROMO DEMO", 23, WHITE, "mm", False)
    if index and e < .17:
        im = Image.blend(im, Image.new("RGBA", im.size, "#dbeeff"), .40 * (1 - e/.17))
    return im.convert("RGB")


def soundtrack(path):
    rate = 44100
    mix = np.zeros(rate * 30)
    rng = np.random.default_rng(541)

    def add(at, samples):
        start = int(at * rate)
        count = min(len(samples), len(mix) - start)
        mix[start:start+count] += samples[:count]

    for beat in range(68):
        at = beat * .44
        t = np.arange(int(rate * .34)) / rate
        kick = np.sin(2*np.pi*(53*t + 2.1*(1-np.exp(-45*t)))) * np.exp(-13*t)
        add(at, kick * (.38 if beat % 4 == 0 else .22))
        step = (0, 0, 3, 0, 7, 5, 3, 0)[(beat//2) % 8]
        hz = 55 * 2 ** (step/12)
        for division in range(2):
            t = np.arange(int(rate * .215)) / rate
            tone = (.54*np.sin(2*np.pi*hz*t) + .2*np.sin(4*np.pi*hz*t) +
                    .12*np.sin(2*np.pi*(hz*4 if division == 0 else hz*6)*t))
            add(at + division*.22, tone * np.minimum(1, t*360) * np.exp(-9*t) * .23)
            add(at + division*.22, rng.normal(0, 1, len(t)) * np.exp(-76*t) * .052)

    for at in KEYS[1:]:
        t = np.arange(int(rate * .42)) / rate
        hit = np.sin(2*np.pi*(43*t + 4*(1-np.exp(-18*t)))) * np.exp(-11*t)
        add(at, .29*hit + .06*rng.normal(0, 1, len(t))*np.exp(-15*t))

    try:
        voice = subprocess.check_output(["espeak", "-s", "149", "-p", "34", "--stdout",
                                         "Stand up, Vanguard!"])
    except FileNotFoundError:
        voice = None
    if voice:
        with wave.open(BytesIO(voice), "rb") as spoken:
            samples = np.frombuffer(spoken.readframes(spoken.getnframes()), dtype="<i2") / 32768
            ratio = rate / spoken.getframerate()
        samples = np.interp(np.arange(int(len(samples)*ratio))/ratio, np.arange(len(samples)), samples)
        mix[:rate*2] *= .4
        add(.20, samples * .60)
        add(.26, samples * .10)
    mix[-rate//2:] *= np.linspace(1, 0, rate//2)
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, rate, 0, "NONE", "not compressed"))
        output.writeframes((np.clip(mix, -1, 1) * 32767).astype("<i2").tobytes())


def main():
    destination = HERE / "cardfight-simulator-promo.mp4"
    with tempfile.TemporaryDirectory() as temp:
        audio = Path(temp) / "score.wav"
        soundtrack(audio)
        command = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                   "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS),
                   "-i", "-", "-i", str(audio), "-c:v", "libx264", "-preset", "fast",
                   "-crf", "17", "-threads", "4", "-pix_fmt", "yuv420p", "-c:a", "aac",
                   "-b:a", "160k", "-movflags", "+faststart", str(destination)]
        with subprocess.Popen(command, stdin=subprocess.PIPE) as encoder:
            for count in range(30 * FPS):
                encoder.stdin.write(frame(count/FPS).tobytes())
            encoder.stdin.close()
            if encoder.wait():
                raise RuntimeError("FFmpeg failed to encode the promo")


if __name__ == "__main__":
    main()
