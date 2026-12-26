"""Run python reflow.py FOOTAGE NATIVE_FFMPEG OUTPUT.mp4 with regular ffmpeg on PATH."""
from pathlib import Path
import subprocess
import sys
import tempfile

from render import AURORA, COAST

CSS = """<style>
  main { display: flex; flex-wrap: wrap; gap: 10px; padding: 10px; }
  video { height: 248px; aspect-ratio: auto; flex-grow: 1; object-fit: cover; }
</style>"""


def compose(work, native, sources, out):
    # Only the input list changes. The native filter reads the decoded frame sizes.
    nodes = "".join(f'<video input="v{i}" />' for i in range(len(sources)))
    (work / "scene.html").write_text(f"{CSS}\n<main>{nodes}</main>", encoding="utf-8")
    inputs = [arg for path in sources for arg in ("-i", path)]
    pads = "".join(f"[{i}:v]" for i in range(len(sources)))
    graph = pads + "layout=w=960:h=526:fps=30:/scene=scene.html[v]"
    subprocess.run([native, "-v", "error", *inputs, "-filter_complex", graph,
                    "-map", "[v]", "-c:v", "ffv1", out], cwd=work, check=True)


def demo(folder, native, output):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)

        def ff(*args):
            subprocess.run(["ffmpeg", "-v", "error", "-n", *args], cwd=work, check=True)

        # Prepare numbered source clips before layout. The portrait take of 02
        # is a center crop of the same footage so only its aspect ratio changes.
        shots = [(COAST, 14), (AURORA, 9), (COAST, 33), (AURORA, 23), (COAST, 47)]
        titles = ["Four clips", "Add clip 05", "Swap 02 to portrait"]
        for step, title in enumerate(titles):
            sources = []
            for i, (name, start) in enumerate(shots[:4 if step == 0 else 5], 1):
                portrait = i in (3, 4) or (step == 2 and i == 2)
                crop = "crop=540:720," if portrait else ""
                label = (f"drawtext=font=Arial:fontsize=64:text='0{i}':fontcolor=white:"
                         "box=1:boxcolor=black@0.60:boxborderw=14:x=(w-tw)/2:y=(h-th)/2")
                source = f"clip{step}-{i}.mkv"
                ff("-ss", str(start + step * 2.4), "-t", "2.4", "-i", folder / name,
                   "-an", "-vf", crop + "setsar=1,fps=30," + label, "-c:v", "ffv1", source)
                sources.append(source)
            compose(work, native, sources, f"wall{step}.mkv")
            header = ("pad=960:600:0:74:black,"
                      f"drawtext=font=Arial:fontsize=32:text='{title}':fontcolor=white:x=12:y=24,"
                      "drawtext=font=Arial:fontsize=20:text='SAME CSS':fontcolor=0xd7ff44:x=w-tw-14:y=30")
            ff("-i", f"wall{step}.mkv", "-vf", header, "-c:v", "ffv1", f"edit{step}.mkv")
        (work / "edits.txt").write_text("".join(f"file edit{i}.mkv\n" for i in range(3)))
        ff("-f", "concat", "-i", "edits.txt", "-c:v", "libx264", "-crf", "17",
           "-pix_fmt", "yuv420p", "-movflags", "+faststart", output)


if __name__ == "__main__":
    demo(*(Path(arg).resolve() for arg in sys.argv[1:]))
