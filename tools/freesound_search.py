"""Search Freesound for candidates per event and download HQ OGG previews.

Usage: FSK=<key> python3 -I tools/freesound_search.py <out_dir outside the repo>
Uses www.freesound.org: the environment's freesound.org secret is broken and the proxy injects it there.
Previews are then trimmed and peak-levelled to -1 dB (ffmpeg silenceremove + volume, libvorbis q6).
Writes <out_dir>/<event>/<slug>.ogg (raw previews) and <out_dir>/meta.json.
Only CC0 and CC-BY (commercial use allowed); never NonCommercial.
"""
import json, os, re, sys, urllib.parse, urllib.request

KEY = os.environ["FSK"]
API = "https://www.freesound.org/apiv2/search/text/"
LIC = 'license:("Creative Commons 0" OR "Attribution")'
EVENTS = {
    "punch_hit": (["punch body heavy", "heavy punch impact", "body punch thud", "punch impact cinematic", "fight punch hit", "kick body impact"], "0.12 TO 1.6", 7),
    "shatter": (["concrete break debris", "brick wall crumble", "rubble debris impact", "concrete smash", "wall demolition", "stone break impact"], "0.5 TO 4", 7),
    "siren": (["uk police siren", "british police siren", "uk ambulance siren", "european two tone siren", "police siren passing"], "4 TO 40", 6),
    "stinger_corrupt": (["horror stinger dark", "dark impact stinger", "horror hit low", "evil drone stinger", "cinematic dark hit"], "0.8 TO 6", 7),
}
WANT = {
    "punch_hit": r"punch|hit|impact|thud|kick|body|fight|blow",
    "shatter": r"concrete|brick|rubble|debris|rock|stone|wall|crumbl|demoli|collapse|smash|break",
    "siren": r"siren|police|ambulance|emergency",
    "stinger_corrupt": r"stinger|sting|hit|impact|horror|dark|evil|drone|boom",
}
AVOID = r"slap|door|glass|ice|knife|ui|quest|computer|glitch|magic|spell|cartoon|pipe|cabinet|swoosh|whoosh|music|loop_\d+bpm|game ?over|bulb"
FIELDS = "id,name,license,username,duration,avg_rating,num_downloads,previews,samplerate,url"


def get(url):
    req = urllib.request.Request(url, headers={"Authorization": "Token " + KEY, "User-Agent": "game-sfx-picker"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def slug(name, sid):
    s = re.sub(r"\.(wav|mp3|ogg|flac|aiff?)$", "", name, flags=re.I).lower()
    s = re.sub(r"[^a-z0-9]+", "_", s).strip("_")[:22].strip("_")
    return f"{s}_{sid}" if s else f"fs{sid}"


def main(out):
    meta = {}
    for ev, (queries, dur, n) in EVENTS.items():
        seen, pool = set(), []
        for q in queries:
            p = urllib.parse.urlencode({"query": q, "filter": f"{LIC} duration:[{dur}]", "fields": FIELDS, "sort": "rating_desc", "page_size": 15})
            for r in json.loads(get(API + "?" + p))["results"]:
                nm = r["name"].lower()
                if r["id"] in seen or (r.get("num_downloads") or 0) < 25 or not re.search(WANT[ev], nm) or re.search(AVOID, nm):
                    continue
                seen.add(r["id"])
                pool.append(r)
        # Best rated with enough downloads to trust the rating; varied queries.
        pool.sort(key=lambda r: ((r.get("avg_rating") or 0) * min(1.0, (r["num_downloads"] / 400) ** 0.5)), reverse=True)
        picks, per = [], {}
        for r in pool:
            if per.get(r["username"], 0) < 2 and len(picks) < n:
                picks.append(r)
                per[r["username"]] = per.get(r["username"], 0) + 1
        os.makedirs(os.path.join(out, ev), exist_ok=True)
        meta[ev] = []
        for r in picks:
            f = slug(r["name"], r["id"])
            data = get(r["previews"]["preview-hq-ogg"])
            with open(os.path.join(out, ev, f + ".ogg"), "wb") as fh:
                fh.write(data)
            meta[ev].append({"f": f, "id": r["id"], "name": r["name"], "user": r["username"], "license": r["license"], "url": r["url"], "dur": round(r["duration"], 2), "rating": round(r.get("avg_rating") or 0, 2), "downloads": r["num_downloads"]})
            print(ev, f, r["license"].split("/")[-3:-1], r["duration"])
    with open(os.path.join(out, "meta.json"), "w") as fh:
        json.dump(meta, fh, indent=1)


main(sys.argv[1])
