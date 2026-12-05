"""Edit the native cargo-run recording and two original-dub ride clips into a promo."""
import argparse
import json
import math
from pathlib import Path
import subprocess
import tempfile
import wave

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1] / "assets"
WIDTH, HEIGHT, FPS = 1280, 720, 30

# Anime excerpts play at their original speed. Gameplay cuts use native scene markers.
EDIT = (
    "rekka-opening",
    "rekka-clip", "ramiel-break-ride", "ramiel-limit-break", "ramiel-attack",
    "kamui-clip", "ethics-break-ride", "ethics-attack", "ethics-drive",
    "ethics-limit-break", "ethics-follow-up", "end",
)
CLIP_FRAMES = {"rekka-clip": 550, "kamui-clip": 440}
DURATION = 56
END_FRAMES = DURATION * FPS


def end_card(path):
    im = Image.new("RGB", (WIDTH, HEIGHT), "#10182d")
    draw = ImageDraw.Draw(im)
    for x in range(-460, WIDTH, 68):
        draw.line((x, HEIGHT, x + 470, 0), fill="#223457", width=2)
    logo = Image.open(ASSETS / "branding/game-logo.png").convert("RGBA")
    logo = logo.crop(logo.getbbox())
    logo.thumbnail((500, 240), Image.Resampling.LANCZOS)
    im.paste(logo, ((WIDTH - logo.width) // 2, 149), logo)
    family = ASSETS / "fonts/BarlowCondensed-Bold.ttf"
    for y, word, size, color in (
        (429, "CARDFIGHT SIMULATOR", 82, "#f5f9ff"),
        (506, "LIMIT BREAK ERA", 38, "#6ee7ff"),
        (642, "FAN PROJECT", 24, "#f5f9ff"),
    ):
        draw.text((WIDTH // 2, y), word, anchor="mm", fill=color,
                  font=ImageFont.truetype(str(family), size))
    im.save(path)


def score(path, timeline):
    rate = 48000
    mix = np.zeros(rate * DURATION)
    rng = np.random.default_rng(541)

    def add(at, samples):
        start = round(at * rate)
        count = min(len(samples), len(mix) - start)
        if count > 0:
            mix[start:start + count] += samples[:count]

    for beat in range(math.ceil(DURATION / .44)):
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

    for name, start, length in timeline:
        if name in CLIP_FRAMES:
            first, stop = (round(frame * rate / FPS) for frame in (start, start + length))
            mix[first:stop] *= .10
        elif name != "rekka-opening":
            t = np.arange(int(rate * .35)) / rate
            hit = np.sin(2*np.pi*(43*t + 4*(1-np.exp(-18*t)))) * np.exp(-11*t)
            add(start / FPS, .24*hit + .05*rng.normal(0, 1, len(t))*np.exp(-15*t))

    mix[-rate//2:] *= np.linspace(1, 0, rate//2)
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, rate, 0, "NONE", "not compressed"))
        output.writeframes((np.clip(mix, -1, 1) * 32767).astype("<i2").tobytes())


def build_timeline(markers):
    starts = {item["scene"]: item["first_frame"] for item in markers}
    lengths = {}
    for index, item in enumerate(markers):
        start = item["first_frame"]
        end = (markers[index + 1]["first_frame"] if index + 1 < len(markers)
               else start + int(item["seconds"] * FPS))
        lengths[item["scene"]] = end - start
    lengths.update(CLIP_FRAMES)
    cursor = 0
    timeline = []
    for name in EDIT:
        length = END_FRAMES - cursor if name == "end" else lengths[name]
        if length <= 0:
            raise ValueError(f"No room for {name} in the {DURATION}-second edit")
        timeline.append((name, cursor, length))
        cursor += length
    return timeline, starts


def render(capture, rekka, kamui, destination):
    markers = json.loads((capture / "scenes.json").read_text())
    timeline, starts = build_timeline(markers)
    with tempfile.TemporaryDirectory() as directory:
        artwork, music = (Path(directory) / name for name in ("end.png", "score.wav"))
        end_card(artwork)
        score(music, timeline)
        filters = []
        video_outputs = []
        audio_outputs = ["[4:a]"]
        for index, (name, start, length) in enumerate(timeline):
            video = f"v{index}"
            source = starts.get(name, 0)
            input_index = {"rekka-clip": 1, "kamui-clip": 2, "end": 3}.get(name, 0)
            filters.append(
                f"[{input_index}:v]fps={FPS},trim=start_frame={source}:end_frame={source + length},"
                f"setpts=PTS-STARTPTS,scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=decrease:"
                f"force_divisible_by=2,pad={WIDTH}:{HEIGHT}:(ow-iw)/2:(oh-ih)/2:color=0x10182d,"
                f"setsar=1,format=yuv420p[{video}]"
            )
            video_outputs.append(f"[{video}]")
            if name in CLIP_FRAMES:
                audio = f"a{index}"
                duration = min(length / FPS, 12.95) if name == "kamui-clip" else length / FPS
                delay = round(start * 48000/FPS)
                filters.append(
                    f"[{input_index}:a]aresample=48000,atrim=duration={duration:.6f},"
                    f"asetpts=PTS-STARTPTS,volume=0.85,afade=d=0.08,"
                    f"afade=t=out:st={duration-.10:.6f}:d=0.10,adelay={delay}S:all=1[{audio}]"
                )
                audio_outputs.append(f"[{audio}]")
        filters.append("".join(video_outputs) + f"concat=n={len(EDIT)}:v=1:a=0[v]")
        filters.append("".join(audio_outputs) +
                       f"amix=inputs={len(audio_outputs)}:duration=first:normalize=0,alimiter=limit=0.92[a]")
        subprocess.run(
            ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-filter_complex_threads", "4",
             "-i", str(capture / "gameplay-animations.mp4"), "-i", str(rekka), "-i", str(kamui),
             "-loop", "1", "-framerate", str(FPS), "-i", str(artwork), "-i", str(music),
             "-filter_complex", ";".join(filters), "-map", "[v]", "-map", "[a]",
             "-frames:v", str(END_FRAMES), "-c:v", "libx264", "-preset", "fast", "-crf", "18",
             "-threads", "4", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart",
             str(destination)],
            check=True,
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path, help="native capture directory with video and scene markers")
    parser.add_argument("rekka", type=Path, help="original episode clip beginning around 35:44")
    parser.add_argument("kamui", type=Path, help="original episode clip beginning around 30:47")
    parser.add_argument("--output", type=Path, default=HERE / "cardfight-simulator-promo.mp4")
    args = parser.parse_args()
    render(args.capture, args.rekka, args.kamui, args.output)
