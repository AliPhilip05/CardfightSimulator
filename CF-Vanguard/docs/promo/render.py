"""Edit the native cargo-run recording and two original-dub ride clips into a promo."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[1] / "assets"
WIDTH, HEIGHT, FPS = 1280, 720, 30

# Source offsets and durations in 30 fps frames. The clips play at original speed.
ANIME = {
    "rekka-ride": (1, 162, 210, 7.0),
    "rekka-reveal": (1, 480, 70, 70 / FPS),
    "kamui-ride": (2, 55, 385, 11.1),
}
EDIT = (
    "rekka-opening", "rekka-ride", "rekka-reveal", "ramiel-break-ride", "ramiel-limit-break",
    "rekka-rear-attack", "rekka-rear-hit", "ramiel-attack", "rekka-drive-one", "rekka-drive-two",
    "kamui-damage", "kamui-opening", "kamui-ride", "ethics-break-ride", "kamui-rear-attack",
    "rekka-guard", "ethics-attack", "ethics-drive", "ethics-limit-break", "ethics-drive-two",
    "ethics-follow-up", "kamui-end", "end",
)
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


def build_timeline(markers):
    starts = {item["scene"]: item["first_frame"] for item in markers}
    lengths = {}
    for index, item in enumerate(markers):
        start = item["first_frame"]
        end = (markers[index + 1]["first_frame"] if index + 1 < len(markers)
               else start + int(item["seconds"] * FPS))
        lengths[item["scene"]] = end - start
    lengths.update({name: segment[2] for name, segment in ANIME.items()})
    cursor = 0
    timeline = []
    for name in EDIT:
        length = END_FRAMES - cursor if name == "end" else lengths[name]
        if length <= 0:
            raise ValueError(f"No room for {name} in the {DURATION}-second edit")
        timeline.append((name, cursor, length))
        cursor += length
    return timeline, starts


def render(capture, rekka, kamui, music, destination):
    markers = json.loads((capture / "scenes.json").read_text())
    timeline, starts = build_timeline(markers)
    with tempfile.TemporaryDirectory() as directory:
        artwork = Path(directory) / "end.png"
        end_card(artwork)
        filters = []
        video_outputs = []
        dialogue_intervals = [f"between(t,{start/FPS:.6f},{(start+length)/FPS:.6f})"
                              for name, start, length in timeline if name in ANIME]
        duck = "+".join(dialogue_intervals)
        filters.append(f"[4:a]aresample=48000,atrim=start=0.70:duration={DURATION},asetpts=PTS-STARTPTS,"
                       f"volume='if({duck},0.12,0.55)':eval=frame,"
                       f"afade=d=0.3,afade=t=out:st={DURATION-.85}:d=0.85[music]")
        audio_outputs = ["[music]"]
        for index, (name, start, length) in enumerate(timeline):
            video = f"v{index}"
            input_index, source, _, audio_length = ANIME.get(
                name, (3 if name == "end" else 0, starts.get(name, 0), length, 0)
            )
            filters.append(
                f"[{input_index}:v]fps={FPS},trim=start_frame={source}:end_frame={source + length},"
                f"setpts=PTS-STARTPTS,scale={WIDTH}:{HEIGHT}:force_original_aspect_ratio=decrease:"
                f"force_divisible_by=2,pad={WIDTH}:{HEIGHT}:(ow-iw)/2:(oh-ih)/2:color=0x10182d,"
                f"setsar=1,format=yuv420p[{video}]"
            )
            video_outputs.append(f"[{video}]")
            if name in ANIME:
                audio = f"a{index}"
                delay = round(start * 48000/FPS)
                filters.append(
                    f"[{input_index}:a]aresample=48000,atrim=start={source/FPS:.6f}:duration={audio_length:.6f},"
                    f"asetpts=PTS-STARTPTS,volume=0.85,afade=d=0.08,"
                    f"afade=t=out:st={audio_length-.10:.6f}:d=0.10,adelay={delay}S:all=1[{audio}]"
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
    parser.add_argument("music", type=Path, help="original Link Joker opening music excerpt")
    parser.add_argument("--output", type=Path, default=HERE / "cardfight-simulator-promo.mp4")
    args = parser.parse_args()
    render(args.capture, args.rekka, args.kamui, args.music, args.output)
