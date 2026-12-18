# Multiplayer

Real-time multiplayer over one WebSocket. The engine speaks a small JSON protocol; any server that speaks it works.
`forja room-server` is a minimal one for local tests and small games. There is no paid service and nothing to sign
up for.

## In a game

1. Put `net_sync` on every object that all players must see move (characters, ball, doors, cars). It must be at the
   scene root.
2. Make a template (an object with `active: false` and `net_sync`) for what each player brings: their character.
3. In a script:

```rhai
fn on_start() { net_join("ws://127.0.0.1:7777", "lobby", "Ana"); }
fn on_net(kind, data) {
    if kind == "joined" { this.me = net_spawn("hero", 0, 1, 0); }       // appears for everyone, owned by us
    if kind == "message" { log(`${data.from} says ${data.data}`); }
}
```

In the character's own script, read the controls only when it is ours:

```rhai
fn on_update(dt) {
    if !net_mine(this.id) { return; }   // the others' copies follow the network
    let a = axis("move");
    translate(this.id, a.x * 5.0 * dt, 0, -a.y * 5.0 * dt);
}
```

`net_mine` is always true outside a room, so the same script works alone.

| Script | What it does |
|---|---|
| `net_join(url, room)`, `net_join(url, room, name)` | Joins a room (creates it if missing). `on_net("joined", #{me, host, room, peers})` when in. Reconnects by itself. |
| `net_create(url, room[, name])` | Joins only if the room does not exist yet. |
| `net_rooms(url)` | Lists the server rooms: `on_net("rooms", [#{room, players}])`. Works before joining. |
| `net_leave()` | Leaves. Changing scene also leaves. |
| `net_joined()`, `net_me()`, `net_is_host()`, `net_peers()` | Who is who. |
| `net_send(value)`, `net_send_to(player, value)` | Messages: `on_net("message", #{from, data})`. |
| `net_spawn(template, x, y, z)` | A copy that appears for everyone, owned by this player. `destroy` removes it for all. |
| `net_take(id)`, `net_owner(id)`, `net_mine(id)` | Authority (below). |
| `net_set(key, value)`, `net_add(key, n)`, `net_get(key)` | Room values kept by the server: score, round, a shared counter. `on_net("var", #{key, value, by})`. |
| `net_correct(id, x, y, z)` | Host only: puts an object back where it should be; its owner slides it there in 0.2 s. |
| `net_simulate(delay_ms, loss)` | Bad network on purpose: ms added each way and the share of position updates lost. |
| `net_ping()` | Round trip to the server, in ms. |

`on_net(kind, data)` reaches every script: `joined`, `peer_joined`, `peer_left`, `host`, `message`, `owner`,
`spawned`, `despawned`, `var`, `rooms`, `error` and `left`.

`net_sync` fields: `rate` (updates per second while it moves, 15), `delay` (seconds drawn in the past, 0.1),
`transfer` (net_take allowed), `fields` (script fields that go along, like `["hp"]` for `this.hp`), `animation`
(the others see the animation the owner plays; with an `animator`, its parameters, triggers and the state of each
layer go along, and the copy goes through the same states) and `on_leave` (`remove` or `host`: what happens to a net_spawn copy
when its maker leaves).

For the AI: the `rooms` MCP tool (and `forja rooms`) lists the rooms of a server and who is in each; `start: true`
runs the local server, `open` creates a room that stays while empty. An object becomes shared with `"net_sync": {}`
in `scene_edit`.

## How it works

- **Rooms.** Players in the same room see the same shared objects. The first player in the room is the **host**;
  when the host leaves, the next one takes over.
- **Authority.** Each shared object has one owner, who moves it and sends its position, rotation, animation and
  shared script fields. Scene objects belong to the host; `net_spawn` copies belong to who made them; `net_take` asks
  for an object whose `net_sync.transfer` is on. The server enforces it: updates from anyone else are dropped. What
  must be the same for all (score, lives, round) goes in room values: only the server changes them, so two players
  adding at the same time both count.
- **Prediction.** What a player owns runs on their device with no wait: their character answers the controls at once.
  When the host corrects it (`net_correct`), it slides to the right place in 0.2 s instead of jumping. `net_take` is
  predicted too: the object is ours at once and goes back if the server gives it to someone else, blending from where
  it is.
- **Interpolation.** The others' objects are drawn in the past, between the two updates around that moment: at least
  `net_sync.delay` seconds (0.1 by default), and more on a slow connection (how late updates arrive, plus one update
  interval), so they never stop to wait. When an update is late anyway, the object keeps its last speed for up to
  0.25 s. The clock they are drawn with walks with each frame and leans slowly to the real clock, so a slow frame does
  not make them jump.
  While another player owns an object, its body turns kinematic here (physics does not fight the network) and its
  nav_agent stops; it gets its body back when it is ours.
- **Clock.** Every second the client pings the server; the ping with the shortest round trip of the last 8 sets the
  server clock. Updates carry the server time at which they arrived.
- **Leaving.** What a player made with `net_spawn` disappears for the others (or stays with the host, with
  `on_leave: "host"`); what they took goes back to the host.
- **Bad network.** `net_simulate(delay_ms, loss)`, or `FORJA_NET_DELAY` and `FORJA_NET_LOSS` for the editor and
  `run`, adds a delay each way and loses that share of position updates (messages, values and ownership are never
  lost, as on a real WebSocket). The `run` report has `net` with the round trip, the delay used, what was lost and
  the KB/s.

## Cost

No room joined: no thread, no resource, no system runs (zero). In a room: one background thread for the socket, and
per step one pass over the `net_sync` objects. Updates are sent only for objects that moved, at most `rate` per
second each (15 by default), so a still scene sends one keep-alive per object per second. With 8 players sending
their character 20 times per second, each player uses 7.6 to 7.8 KB/s (sent plus received) and the network step costs
0.02 ms. Numbers in `docs/BENCH.md` ("Navigation and multiplayer").

## Protocol (version 1)

JSON text messages over a WebSocket. `t` is the kind. Positions are `[x, y, z]` in meters; rotations are quaternions
`[x, y, z, w]`.

Client to server:

| `t` | Fields | Meaning |
|---|---|---|
| `join` | `room`, `name` | Enter a room (leaves the current one). |
| `leave` | | Leave the room. |
| `state` | `o`: list of `[nid, x, y, z, qx, qy, qz, qw]`, optionally with `{f: fields, a: animation, o: once}` | Objects this player owns. Positions in cm precision, rotations with 3 digits. |
| `spawn` | `nid`, `tpl`, `p` | A copy of template `tpl` at `p`, owned by the sender. |
| `despawn` | `nid` | The owner removed it. |
| `own` | `nid` | Ask to own the object. |
| `msg` | `d`, optional `to` | Message to everyone else, or to one player. |
| `ping` | `c` | Client time in ms; answered with `pong`. |
| `set` | `k`, `v` | Change a room value. |
| `add` | `k`, `n` | Add to a room value (the server adds). |
| `fix` | `nid`, `p` | Host only: correct an object; sent to its owner. |
| `rooms` | | List rooms (no join needed). |
| `open` | `room` | Create a room that stays while empty (tools). |

Server to client:

| `t` | Fields | Meaning |
|---|---|---|
| `welcome` | `v`, `you`, `host`, `time`, `peers` [`{id, name}`], `owners` {nid: id}, `spawned` [`{nid, tpl, owner, p}`], `o` | Joined. `o` has the last state of each object. |
| `joined` | `peer` `{id, name}` | Someone came in. |
| `left` | `peer`, `host` | Someone left; `host` is the host now. |
| `host` | `peer` | The host changed. |
| `state` | `time`, `o` | Positions from the owners, sent together every 50 ms. Each entry ends with the ms after `time` when it arrived. |
| `spawn` | `nid`, `tpl`, `owner`, `p` | Someone made a copy. |
| `despawn` | `nid` | It was removed. |
| `owner` | `nid`, `owner` | Ownership changed (sent to everyone, the asker included). |
| `msg` | `from`, `d` | A message. |
| `pong` | `c`, `time` | Answer to `ping`, with the server time in ms. |
| `var` | `k`, `v`, `by` | A room value changed. `welcome` has all of them in `vars`. |
| `fix` | `nid`, `p` | The host corrected one of your objects. |
| `rooms` | `list` [`{room, players}`] | Answer to `rooms`. |
| `opened` | `room` | Answer to `open`. |
| `error` | `why` | Something was refused. |

Objects without an entry in `owners` belong to the host. Shared object ids (`nid`) are the scene object ids; copies
made with `net_spawn` are named `template@player#n`.

The example server keeps up to 64 players per room and messages of up to 64 KB, all in memory.

## Testing

```sh
forja room-server                       # ws://127.0.0.1:7777
forja room-server --addr 0.0.0.0:7777   # phones on the same Wi-Fi
```

`crates/forja_runtime/tests/multiplayer.rs` runs two games against the example server with 150 ms each way and 2%
of the updates lost, and checks rooms, authority, interpolation, prediction, messages, room values, script fields and
the host hand-over; and one game with 7 bots for the data use of 8 players. `scripts/proof-network.sh` does the same
with `forja run` on `test_scenes/network`, plus the 50 agents crossing a corridor.

Not in this round: matchmaking, accounts, voice chat, a server published on the internet.
