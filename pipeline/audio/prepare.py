#!/usr/bin/env python3
"""Cut, layer and normalise the sound candidates (pipeline/audio/candidates.json)
into assets/sfx/<event>/<id>.ogg: mono, 44.1 kHz, peak at -1 dBFS, Vorbis q5.

  python3 -I pipeline/audio/prepare.py <packs_dir> [event ...]

<packs_dir> holds the OpenGameArt packs fetched and extracted by fetch_oga.py
(pipeline/audio/sources.json lists them: all CC0)
(one folder per pack slug, archives unpacked under ex/ or kept as files under dl/).
A path that doesn't match exactly is looked up by file name inside its pack.
Ported from Second-Hand; adds "loop" candidates (seamless ambience beds).
"""
import json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
OUT = os.path.join(REPO, "assets", "sfx")


def resolve(packs, rel):
    slug = rel.split("/", 1)[0]
    for base in ("ex", "dl", ""):
        p = os.path.join(packs, base, rel)
        if os.path.isfile(p):
            return p
    name = os.path.basename(rel)
    for base in ("ex", "dl", ""):
        for root, _dirs, files in os.walk(os.path.join(packs, base, slug)):
            if name in files and "__MACOSX" not in root:
                return os.path.join(root, name)
    raise FileNotFoundError(rel)


def regions(path, db=-35, gap=0.15):
    """Non-silent [start, end] regions of a file."""
    r = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "silencedetect=noise=%ddB:d=%g" % (db, gap), "-f", "null", "-"],
                       capture_output=True, text=True).stderr
    dur = float(re.search(r"Duration: (\d+):(\d+):([\d.]+)", r).groups()[2]) + 60 * float(re.search(r"Duration: (\d+):(\d+)", r).groups()[1])
    starts = [float(x) for x in re.findall(r"silence_start: ([\d.]+)", r)]
    ends = [float(x) for x in re.findall(r"silence_end: ([\d.]+)", r)]
    out, t = [], 0.0
    for s, e in zip(starts, ends + [dur] * (len(starts) - len(ends))):
        if s - t > 0.05:
            out.append([t, s])
        t = e
    if dur - t > 0.05:
        out.append([t, dur])
    return out or [[0.0, dur]]


def peak_db(path):
    r = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "volumedetect", "-f", "null", "-"], capture_output=True, text=True).stderr
    m = re.search(r"max_volume: (-?[\d.]+) dB", r)
    return float(m.group(1)) if m else 0.0


def cut(src, c, tmp):
    start = float(c.get("start_s", 0.0))
    if "segment" in c:
        reg = regions(src)
        start = reg[min(int(c["segment"]), len(reg) - 1)][0]
    max_s = float(c.get("max_s", 4.0))
    af = ["atrim=start=%g" % start, "asetpts=N/SR/TB"]
    # Drop leading silence below -50 dB (a late onset reads as latency in game),
    # then keep max_s from the onset.
    af.append("silenceremove=start_periods=1:start_threshold=-50dB")
    af += ["atrim=duration=%g" % max_s, "asetpts=N/SR/TB"]
    if c.get("reverse"):
        af.append("areverse")
    if "rate" in c:
        af.append("asetrate=44100*%g,aresample=44100" % float(c["rate"]))
    if not c.get("loop"):
        fade = min(0.25, max_s * 0.3)
        af.append("afade=t=out:st=%g:d=%g" % (max(0.0, max_s / float(c.get("rate", 1.0)) - fade), fade))
    if c.get("reverse"):
        af.append("afade=t=in:d=0.08")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", src, "-ac", "1", "-ar", "44100", "-af", ",".join(af), tmp], check=True)


def make_loop(src, c, tmp, td):
    """A seamless bed: cut max_s + X, then fold the last X seconds (fading
    out) over the first X (fading in), so the end runs into the start."""
    x = float(c.get("xfade_s", 2.0))
    c2 = dict(c, max_s=float(c["max_s"]) + x)
    long = os.path.join(td, "long.wav")
    cut(src, c2, long)
    L = float(c["max_s"])
    # The same file as two inputs: asplit stalls amix (output came out empty).
    fc = ("[0:a]atrim=start=0:end=%g,asetpts=N/SR/TB,afade=t=in:d=%g[m];"
          "[1:a]atrim=start=%g:end=%g,asetpts=N/SR/TB,afade=t=out:d=%g[t];"
          "[m][t]amix=inputs=2:normalize=0:duration=first") % (L, x, L, L + x, x)
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", long, "-i", long, "-filter_complex", fc, tmp], check=True)


def build(packs, event, c):
    srcs = c["src"] if isinstance(c["src"], list) else [c["src"]]
    with tempfile.TemporaryDirectory() as td:
        parts = []
        for i, s in enumerate(srcs):
            p = os.path.join(td, "p%d.wav" % i)
            if c.get("loop"):
                make_loop(resolve(packs, s), c, p, td)
            else:
                cut(resolve(packs, s), c, p)
            parts.append(p)
        mixed = parts[0]
        if len(parts) > 1:
            mixed = os.path.join(td, "mix.wav")
            cmd = ["ffmpeg", "-y", "-loglevel", "error"]
            for p in parts:
                cmd += ["-i", p]
            cmd += ["-filter_complex", "amix=inputs=%d:normalize=0:duration=longest" % len(parts), mixed]
            subprocess.run(cmd, check=True)
        gain = -1.0 - peak_db(mixed) + float(c.get("gain_db", 0.0))
        os.makedirs(os.path.join(OUT, event), exist_ok=True)
        out = os.path.join(OUT, event, c["id"] + ".ogg")
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", mixed, "-af", "volume=%gdB" % gain, "-c:a", "libvorbis", "-q:a", "5", out], check=True)
        return out


def main():
    packs = sys.argv[1]
    only = set(sys.argv[2:])
    man = json.load(open(os.path.join(HERE, "candidates.json")))
    for event, e in man["events"].items():
        if only and event not in only:
            continue
        for c in e["candidates"]:
            try:
                out = build(packs, event, c)
                print("ok  %-14s %-18s %6d B" % (event, c["id"], os.path.getsize(out)))
            except Exception as ex:
                print("ERR %-14s %-18s %s" % (event, c["id"], ex))


if __name__ == "__main__":
    main()
