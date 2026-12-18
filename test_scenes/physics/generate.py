"""Builds the physics test scenes (U7):
- relief: a relief with a round hill, a 22 degree ramp and a 12 degree ramp, dynamic bodies on it (balls that roll,
  boxes that rest, a ball dropped fast from high up) and a car that drives up the gentle ramp;
- people: a character (models/figure.glb, animations/base.glb from test_scenes/animation) with a ragdoll and a cape,
  hit in the chest so it falls, and getting up; a flag on a pole in the wind;
- ten: 10 ragdolls falling at once and a 12 x 16 cape; ten_still: the same standing (the LIGHTWEIGHT numbers).
Usage, in this folder: python3 generate.py"""
import json, math, random, struct, zlib

def png(path, w, h, rows, gray16=False):
    """rows: list of byte strings, one per line, already in the pixel format."""
    raw = b"".join(b"\0" + r for r in rows)
    def chunk(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    head = struct.pack(">IIBBBBB", w, h, 16 if gray16 else 8, 0 if gray16 else 2, 0, 0, 0)
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))

SIZE, TOP, N = 80.0, 16.0, 257          # 80 m x 80 m, up to 16 m high, 257 x 257 points (31 cm apart)
STEEP, GENTLE = math.tan(math.radians(22)), math.tan(math.radians(12))

def height(x, z):
    """Height in meters at (x, z), with the terrain centered on 0."""
    r = math.hypot(x + 20, z)
    hill = 10 * (0.5 + 0.5 * math.cos(math.pi * r / 16)) if r < 16 else 0.0
    # Ramp rising along +x from x = 6, 22 degrees for z < 0 and 12 degrees for z > 0 (blended over 6 m).
    k = min(1.0, max(0.0, (z + 3) / 6))
    ramp = min(max(x - 6, 0.0), 26.0) * (STEEP * (1 - k) + GENTLE * k)
    return 1.0 + hill + ramp

def at(i, j):
    return (i / (N - 1) - 0.5) * SIZE, (j / (N - 1) - 0.5) * SIZE

rows = []
for j in range(N):
    rows.append(b"".join(struct.pack(">H", round(min(height(*at(i, j)), TOP) / TOP * 65535)) for i in range(N)))
png("images/relief.png", N, N, rows, gray16=True)

random.seed(7)
def texture(path, base, spread):
    rows = []
    for _ in range(64):
        rows.append(bytes(max(0, min(255, c + random.randint(-spread, spread))) for _ in range(64) for c in base))
    png(path, 64, 64, rows)
texture("images/grass.png", (92, 140, 70), 14)
texture("images/dirt.png", (130, 104, 78), 12)

def ground(x, z): return height(x, z)
def body(id, shape, size, x, z, lift, color, extra=None):
    o = {"id": id, "tags": ["body"], "position": [x, round(ground(x, z) + lift, 3), z],
         "components": {"mesh": {"shape": shape, "size": size, "color": color}, "collider": {}, "rigidbody": {"kind": "dynamic"}}}
    o["components"].update(extra or {})
    return o

ROLL = {"rigidbody": {"kind": "dynamic", "angular_damping": 0.6}}
objs = [
    {"id": "camera", "position": [-2, 26, 52], "rotation": [-28, 0, 0], "components": {"camera": {"fov": 60.0}}},
    {"id": "sun", "rotation": [-45, 30, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}},
    {"id": "ground", "position": [0, 0, 0], "components": {"terrain": {"heightmap": "images/relief.png", "size": [SIZE, TOP, SIZE],
        "layers": [{"texture": "images/grass.png"}, {"texture": "images/dirt.png"}], "texture_scale": 4.0}}},
    {"id": "judge", "components": {"script": {"path": "scripts/judge.rhai"}}},
    # Balls start on the side of the hill and roll down.
    # Rolling resistance (angular damping), or they roll to the edge of the world.
    body("ball_big", "sphere", [1, 1, 1], -13, 3, 0.55, "#e5484d", ROLL),
    body("ball_small", "sphere", [0.3, 0.3, 0.3], -16, -6, 0.2, "#f5a524", ROLL),
    body("ball_side", "sphere", [0.6, 0.6, 0.6], -20, 9, 0.35, "#3e63dd", ROLL),
    # Dropped from 40 m: reaches about 28 m/s when it hits the ramp.
    body("ball_fast", "sphere", [0.4, 0.4, 0.4], 22, 8, 40.0, "#8e4ec6"),
    # Boxes resting on the ramps and on flat ground.
    body("box_steep", "box", [1, 1, 1], 18, -14, 0.75, "#30a46c"),
    body("box_gentle", "box", [1, 1, 1], 18, 14, 0.65, "#12a594"),
    body("box_flat", "box", [1.2, 0.6, 0.8], 0, 28, 0.35, "#ad7f58"),
    body("box_long", "box", [0.5, 0.5, 2.5], 24, -22, 0.9, "#6e56cf"),
    # A lying capsule on the gentle ramp.
    body("capsule", "capsule", [0.6, 1.6, 0.6], 26, 22, 0.8, "#d6409f", {"rigidbody": {"kind": "dynamic", "angular_damping": 0.5}}),
    # A car that drives up the gentle ramp and stops on it.
    {"id": "car", "tags": ["car"], "position": [-4, round(ground(-4, 24) + 1.2, 3), 24], "rotation": [0, -90, 0],
     "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4], "color": "#d9534f"}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1100},
        "vehicle": {"grip": 2.0, "wheels": [{"object": "car_w0", "steer": True}, {"object": "car_w1", "steer": True}, {"object": "car_w2", "drive": True}, {"object": "car_w3", "drive": True}]},
        "script": {"path": "scripts/car.rhai"}}},
]
for k, (x, z) in enumerate([(-0.85, -1.3), (0.85, -1.3), (-0.85, 1.3), (0.85, 1.3)]):
    objs.append({"id": f"car_w{k}", "parent": "car", "position": [x, -0.35, z], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7], "color": "#15171a"}}})
json.dump({"settings": {"sky_color": "#9fc4e8", "ambient_brightness": 180.0}, "objects": objs}, open("scenes/relief.scene.json", "w"), indent=1)


# ---------------------------------------------------------------- people: ragdoll, cape and flag
def person(id, x, z, extra=None, cape=True, turn=0):
    out = [{"id": id, "tags": ["person"], "position": [x, 0, z], "rotation": [0, turn, 0], "components": {
        "model": {"path": "models/figure.glb", "animations_from": ["animations/base.glb"], "animation": "parado"},
        "ragdoll": {}, **(extra or {})}}]
    if cape:
        # A capsule on the back that the cape goes around (sensor: it pushes only the cloth).
        # The figure looks to +Z: its back is -Z.
        out.append({"id": id + "_back", "parent": id, "position": [0, 1.25, -0.04], "components": {"collider": {"shape": "capsule", "size": [0.36, 0.5, 0.36], "sensor": True}}})
        out.append({"id": id + "_cape", "parent": id, "position": [0, 1.48, -0.2], "components": {"cloth": {"size": [0.5, 0.75], "points": [12, 16], "color": "#2f6fb0", "wind": [0, 0, -1.5], "gust": 0.5, "colliders": [id + "_back"]}}})
    return out

people = [
    {"id": "camera", "position": [0, 2.2, 6.5], "rotation": [-12, 0, 0], "components": {"camera": {"fov": 55.0}}},
    {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 8000, "shadows": True}}},
    {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#6f7a66"}, "collider": {}}},
    {"id": "judge", "components": {"script": {"path": "scripts/people.rhai"}}},
    {"id": "pole", "position": [2.2, 1.5, -1], "components": {"mesh": {"shape": "cylinder", "size": [0.08, 3, 0.08], "color": "#9aa0a6"}, "collider": {}}},
    {"id": "flag", "position": [2.2 + 0.6, 2.85, -1], "components": {"cloth": {"size": [1.2, 0.8], "points": [20, 14], "pin": "left", "color": "#e5484d", "wind": [6, 0, 1], "gust": 0.6}}},
] + person("hero", -0.6, 0, cape=False) + person("other", 0.9, 0.4, turn=150)
json.dump({"settings": {"sky_color": "#a9c8e8", "ambient_brightness": 200.0}, "objects": people}, open("scenes/people.scene.json", "w"), indent=1)

ten = [
    {"id": "camera", "position": [0, 4, 11], "rotation": [-18, 0, 0], "components": {"camera": {"fov": 55.0}}},
    {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 8000, "shadows": True}}},
    {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#6f7a66"}, "collider": {}}},
    {"id": "judge", "components": {"script": {"path": "scripts/ten.rhai"}}},
]
for i in range(10):
    ten += person(f"p{i}", (i % 5 - 2) * 1.6, (i // 5) * 2.0 - 1.0, {"ragdoll": {"active": True}}, cape=i == 0)
json.dump({"settings": {"sky_color": "#a9c8e8", "ambient_brightness": 200.0}, "objects": ten}, open("scenes/ten.scene.json", "w"), indent=1)
# The same ten standing (animation, no ragdoll): the base of the ragdoll cost in docs/BENCH.md.
still = json.loads(json.dumps(ten).replace('"active": true', '"active": false'))
json.dump({"settings": {"sky_color": "#a9c8e8", "ambient_brightness": 200.0}, "objects": still}, open("scenes/ten_still.scene.json", "w"), indent=1)
