"""Builds the network proof: scene "network" (two players, a ball and a shared counter) and scene "corridor" (50
agents crossing a corridor). Run: python3 test_scenes/network/generate.py"""
import json, os

here = os.path.dirname(os.path.abspath(__file__))
def save(name, objects, settings=None):
    with open(os.path.join(here, "scenes", name + ".scene.json"), "w") as f:
        json.dump({"settings": settings or {"sky_color": "#9fc4e8", "ambient_brightness": 400.0}, "objects": objects}, f, indent=1)

sun = {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}}
def box(id, at, size, color="#c9ced8"):
    return {"id": id, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": color}, "collider": {}}}

# Two players: each brings its hero (net_spawn), the host moves the ball until the other takes it.
save("network", [
    {"id": "camera", "position": [3, 14, 12], "rotation": [-50, 0, 0], "components": {"camera": {"fov": 55.0}}},
    sun,
    box("floor", [3, -0.5, 3], [24, 1, 24], "#6aa85c"),
    {"id": "hero", "active": False, "position": [0, 1, 0], "components": {
        "mesh": {"shape": "capsule", "size": [0.7, 1.6, 0.7], "color": "#2f6feb"},
        "net_sync": {"rate": 20, "fields": ["hp"]}, "script": {"path": "scripts/hero.rhai"}}},
    {"id": "ball", "position": [3, 1, 0], "components": {"mesh": {"shape": "sphere", "size": [0.6, 0.6, 0.6], "color": "#e5484d"}, "net_sync": {"rate": 20}}},
    {"id": "count_text", "components": {"text": {"text": "0", "size": 48, "anchor": "top", "offset": [0, 40]}}},
    {"id": "brain", "components": {"script": {"path": "scripts/player.rhai"}}},
])

# 50 agents, 25 each way, from one square to the other through a corridor 20 m long and 6 m wide.
agents = []
for side, letter in ((-1, "a"), (1, "b")):
    for row in range(5):
        for lane in range(5):
            agents.append({"id": f"{letter}{row * 5 + lane}", "position": [side * (14 + row * 1.5), 0.8, -2.2 + lane * 1.1], "components": {
                "mesh": {"shape": "capsule", "size": [0.7, 1.6, 0.7], "color": "#e5484d" if side < 0 else "#2f6feb"},
                "nav_agent": {"speed": 3, "agent_radius": 0.35, "stop_distance": 0.2}, "script": {"path": "scripts/walker.rhai"}}})
save("corridor", [
    {"id": "camera", "position": [0, 40, 8], "rotation": [-80, 0, 0], "components": {"camera": {"fov": 55.0}}},
    sun,
    box("floor", [0, -0.5, 0], [60, 1, 60], "#6aa85c"),
    box("north", [0, 0.75, -16.5], [20, 1.5, 27]),
    box("south", [0, 0.75, 16.5], [20, 1.5, 27]),
    {"id": "judge", "components": {"script": {"path": "scripts/judge.rhai"}}},
] + agents)

def plan(name, data):
    with open(os.path.join(here, name), "w") as f: json.dump(data, f, indent=1)
plan("proof.json", {"scene": "network", "frames": 660, "track": ["ball"], "expect": [
    "get_var(\"count\") == 10", "get_var(\"peers_seen\") == 2", "get_var(\"remote_jumps\") == 0", "get_var(\"remote_stops\") == 0",
    "get_var(\"own_lag_steps\") == 0", "get_var(\"ping\") > 250"]})
plan("proof_corridor.json", {"scene": "corridor", "frames": 1500, "until": "get_var(\"arrived\", 0) == 50", "screenshots": [200, 420], "screen": [1200, 700],
    "expect": ["get_var(\"arrived\", 0) == 50", "get_var(\"closest\") > 0.6", "get_var(\"stuck\", 0) == 0"]})
