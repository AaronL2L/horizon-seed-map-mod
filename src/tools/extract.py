"""Prepare gen/ a partir des donnees de generation du jeu installe (cache d'Horizon).
Garde seulement ce que la carte utilise : bruits et densites du climat, parametres des biomes, placement des structures."""
import json, os, re, struct, glob
wg = max(glob.glob(os.path.join(os.environ["APPDATA"], "horizon/.horizon-cache/mod-content/*/worldgen")), key=os.path.getmtime)
out = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "gen")
def load(n):
    d = json.load(open(os.path.join(wg, n), encoding="utf-8"))
    return {k: json.loads(v) if isinstance(v, str) else v for k, v in d.items()}
dens, noises, settings = load("densities.json"), load("noises.json"), load("settings.json")
KEYS = ["temperature", "vegetation", "continents", "erosion", "depth", "ridges"]
routers = {d: {k: settings["minecraft:" + d]["noise_router"][k] for k in KEYS} for d in ("overworld", "nether")}
used, un = {}, {}
def walk(v):
    if isinstance(v, str):
        if v in dens and v not in used:
            used[v] = dens[v]; walk(dens[v])
        elif v in noises: un[v] = noises[v]
    elif isinstance(v, dict):
        for x in v.values(): walk(x)
    elif isinstance(v, list):
        for x in v: walk(x)
walk(routers)
short = lambda s: s.split(":")[-1]
tags, structs, sets = load("biome_tags.json"), load("structures.json"), load("structure_sets.json")
json.dump({"routers": routers, "densities": used, "noises": un, "sets": sets, "biome_tags": tags,
           "structures": {k: {"biomes": v.get("biomes")} for k, v in structs.items()}},
          open(os.path.join(out, "gen.json"), "w", encoding="utf-8"), separators=(",", ":"))
html = open(os.path.join(os.path.dirname(out), "..", "..", "horizon-seed-map", "src", "ui.src.html"), encoding="utf-8").read()
cols = dict(re.findall(r"(\w+):'#([0-9a-f]{6})'", re.search(r"const COL=\{(.*?)\};", html).group(1)))
cols.setdefault("ice_caves", "8fc6e8")
params = {d: json.load(open(os.path.join(wg, "biome_parameters", d + ".json")))["biomes"] for d in ("overworld", "nether")}
names = sorted({short(e["biome"]) for p in params.values() for e in p} | {"the_end", "end_highlands", "end_midlands", "end_barrens", "small_end_islands"})
with open(os.path.join(out, "biomes.rs"), "w") as f:
    f.write("// genere par tools/extract.py\npub const BIOMES: [(&str, u32); %d] = [\n" % len(names))
    for n in names: f.write('    ("%s", 0x%s),\n' % (n, cols.get(n, "808080")))
    f.write("];\n")
f32 = lambda x: struct.unpack("f", struct.pack("f", x))[0]
q = lambda x: int(f32(f32(x) * 10000.0))
for d, p in params.items():
    with open(os.path.join(out, d + ".bin"), "wb") as f:
        for e in p:
            r = e["parameters"]; row = []
            for k in ("temperature", "humidity", "continentalness", "erosion", "depth", "weirdness"):
                a = r[k] if isinstance(r[k], list) else [r[k], r[k]]
                row += [q(a[0]), q(a[1])]
            f.write(struct.pack("<13hB", *row, q(r.get("offset", 0.0)), names.index(short(e["biome"]))))
print(len(used), "densites", len(un), "bruits", len(names), "biomes", [n for n in names if n not in cols])
