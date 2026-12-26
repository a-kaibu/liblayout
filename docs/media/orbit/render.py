"""Rebuild Night Shift from NASA's silent 720p ISS time lapses. Python 3.10+."""
import argparse
import hashlib
import json
import math
import random
import subprocess
import sys
import tempfile
import wave
from array import array
from pathlib import Path

HERE = Path(__file__).resolve().parent
AURORA = "iss029_aurora_20110917_720p.mp4"
COAST = "iss028_nighttime_20110819_720p.mp4"
SOURCES = {
    AURORA: "bdb30be02d028f903c820f4424eddf36036a504d90671ff4151e442940788960",
    COAST: "3697433659d6f571b3367a2f3945ce23dc441fb1004becd9bd90a9e438d507c6",
}
# Scene, seconds, then (source, in-point in seconds) in HTML document order.
CUTS = [
    ("titles", 3, [(COAST, 8), None]),
    ("cities", 3, [(COAST, 11), (COAST, 25), (COAST, 36), None]),
    ("pulse", 1.5, [(COAST, 15), (COAST, 27), (AURORA, 4)]),
    ("aurora", 3, [(AURORA, 8), (AURORA, 14)]),
    ("pulse", 1.5, [(AURORA, 21), (COAST, 43), (COAST, 49)]),
    ("dawn", 3, [(COAST, 51.5)]),
]


def sound(path):
    """Original synthetic air, impact and shutter effects timed to the cuts."""
    rate = 48000
    rng = random.Random(14)
    samples = array("f", [0]) * (15 * rate)
    air = 0
    for i in range(len(samples)):
        air += 0.015 * (rng.uniform(-1, 1) - air)
        samples[i] = 0.42 * air
    for cue in [0.32, 3, 6, 6.5, 7, 7.5, 10.5, 11, 11.5, 12]:
        impact = cue in (0.32, 3, 7.5, 12)
        span = 0.55 if impact else 0.12
        noise = 0
        for i in range(int(-span * rate), int(1.4 * rate)):
            j = int(cue * rate) + i
            if j < 0:
                continue
            t = i / rate
            noise += (0.03 + 0.35 * math.exp(-18 * abs(t))) * (rng.uniform(-1, 1) - noise)
            samples[j] += noise * 0.64 * math.exp(-abs(t) * (7 if impact else 47))
            if t >= 0:
                phase = (44 if impact else 90) * t + 4 * (1 - math.exp(-32 * t))
                samples[j] += (0.65 if impact else 0.27) * math.sin(math.tau * phase) * math.exp(-t * (4 if impact else 24))
    pcm = array("h", (int(29200 * math.tanh(v) * min(1, i / 3000, (len(samples)-i)/24000))
                      for i, v in enumerate(samples)))
    if sys.byteorder != "little":
        pcm.byteswap()
    with wave.open(str(path), "wb") as out:
        out.setparams((1, 2, rate, 0, "NONE", ""))
        out.writeframes(pcm.tobytes())


def render(folder, destination, ffmpeg_only):
    for name, digest in SOURCES.items():
        if hashlib.sha256((folder / name).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Unexpected footage version: {name}")
    ffmpeg = ["ffmpeg", "-nostdin", "-v", "error", "-n"]
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        playlist = []
        for index, (scene, duration, layers) in enumerate(CUTS):
            print(f"Rendering {index + 1}/{len(CUTS)}: {scene}", flush=True)
            cmd = ffmpeg.copy()
            for layer in layers:
                if layer is None:
                    cmd += ["-f", "lavfi", "-i", f"color=0xd7ff44:s=1280x600:r=30:d={duration}"]
                else:
                    name, start = layer
                    cmd += ["-ss", str(start), "-t", str(duration), "-i", folder / name]
            if ffmpeg_only:
                # Fixed FFmpeg graphs and explicit keyframes. No liblayout files are loaded.
                reference = HERE.parent / "ffmpeg"
                spec = scene + ".json"
                (work / spec).write_bytes((reference / spec).read_bytes())
                cmd += ["-/filter_complex", reference / (scene + ".ffgraph")]
            else:
                spec = f"{index}.json"
                subprocess.run(["layout", "compile", HERE / (scene + ".html"),
                                "--size", "1280x600", "--fps", "30", "-o", spec], cwd=work, check=True)
                count = len(json.loads((work / spec).read_bytes())["inputs"])
                for label in range(count - len(layers)):
                    cmd += ["-loop", "1", "-framerate", "30", "-t", str(duration),
                            "-i", f"{index}.text{label}.png"]
                pads = "".join(f"[{i}:v]" for i in range(count))
                cmd += ["-filter_complex", pads + f"libplacebo_scene=w=1280:h=600:fps=30:/scene={spec}[out]"]
            cmd += ["-map", "[out]", "-an", "-r", "30",
                    "-frames:v", str(int(duration * 30)), "-pix_fmt", "yuv420p",
                    "-c:v", "ffv1", f"{index}.mkv"]
            subprocess.run(cmd, cwd=work, check=True)
            playlist.append(f"file '{index}.mkv'\n")
        (work / "cuts.txt").write_text("".join(playlist), encoding="ascii")
        sound(work / "fx.wav")
        subprocess.run(ffmpeg + [
            "-f", "concat", "-i", "cuts.txt", "-i", "fx.wav",
            "-map", "0:v", "-map", "1:a", "-vf", "fps=30,fade=out:st=14.6:d=0.4",
            "-c:v", "libx264", "-crf", "18", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart",
            "-metadata", "comment=ISS imagery courtesy of NASA. Independent liblayout demo.",
            destination], cwd=work, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ffmpeg-only", action="store_true", help="Use FFmpeg graphs and drawtext")
    parser.add_argument("folder", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    render(args.folder.resolve(), args.destination.resolve(), args.ffmpeg_only)
