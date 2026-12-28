# Rhai scripts

Functions the engine calls (all optional). `this` holds the object's state; `this.id` and `this.params` already exist.

```rust
fn on_start() { this.score = 0; }
fn on_update(dt) {
    let a = axis("move");
    let v = velocity(this.id);
    set_velocity(this.id, a.x * 5.0, v.y, -a.y * 5.0);
    if just_pressed("jump") && grounded(this.id) { impulse(this.id, 0, 6, 0); }
}
fn on_collision(other) { if has_tag(other, "coin") { destroy(other); } }
fn on_tap() { log("tapped " + this.id); }   // needs a collider
```

Short examples:
```rust
// Enemy with nav_agent: chases the player and reports when it gets there.
fn on_start() { follow(this.id, "player"); }
fn on_arrive() { set_var("state", "lose"); }
fn on_no_path() { log("no path to the player"); }
```
```rust
// Phone: the player left for another app. Save now, and pause until the game comes back.
fn on_app(state) {
    if state == "background" { save("coins", get_var("coins", 0)); set_time_scale(0); } else { set_time_scale(1); }
}
```
```rust
// A hit with a place and a strength: a spark where it was, louder and harder for a faster one.
fn on_collision(other, hit) {
    if hit.speed < 2.0 { return; }
    create("spark", hit.x, hit.y, hit.z);
    play_sound("sounds/hit.ogg", #{volume: min(hit.speed / 20.0, 1.0)});
}
```
```rust
// Tile map: breaks the tile under the tapped point and creates a coin in its place.
fn break_tile(x, y) {
    let c = tile_at("map", x, y);
    if c.tile >= 0 { set_tile("map", c.column, c.row, -1); let p = tile_center("map", c.column, c.row); create("coin", p.x, p.y, p.z); }
}
```
```rust
// Shared code in another file (a module): scripts/car_sound.rhai has fn start(id) { ... } and fn stop(id) { ... }.
// The path is from the project folder, or next to this script; ".rhai" is optional. Keep modules in scripts/: it
// goes into the app with the game, so the import works the same on the computer and on the phone.
// `private fn` stays inside the module.
// A module can import other modules, at any depth, with the same rule at every level: a short name ("mix",
// "deep/curve") is looked for next to the file that imports it, a full path ("scripts/lib/mix") from the project
// folder. scripts/car_sound.rhai can have `import "mix" as mix;` for scripts/mix.rhai.
import "scripts/car_sound" as car_sound;
fn on_start() { car_sound::start(this.id); }
```
```rust
// Showroom camera around the point (0, 1, 0): one finger turns it, two fingers zoom (the mouse wheel or the
// trackpad pinch on the computer). The turn follows the finger by the screen height: touch() x is a fraction of
// the width, so times aspect.
fn on_start() { this.yaw = 0.0; this.pitch = 15.0; this.dist = 6.0; this.last = (); }
fn on_update(dt) {
    let t = touch();
    let p = pinch();
    if t.down && !p.active {
        if this.last != () {
            this.yaw -= (t.x - this.last.x) * screen_size().aspect * 180.0;
            this.pitch = max(5.0, min(60.0, this.pitch + (t.y - this.last.y) * 90.0));
        }
        this.last = t;
    } else { this.last = (); }
    this.dist = max(3.0, min(12.0, this.dist / p.scale));
    let yaw = this.yaw * PI() / 180.0;
    let pitch = this.pitch * PI() / 180.0;
    set_position(this.id, this.dist * cos(pitch) * sin(yaw), 1.0 + this.dist * sin(pitch), this.dist * cos(pitch) * cos(yaw));
    look_at(this.id, 0, 1, 0);
}
```
```rust
// Phone controls with two fingers at the same time: the "move" joystick walks and any other finger turns the view.
// touches() has only the free fingers, so the one on the joystick is not there. Each finger is followed by its id: with
// touch() alone, the finger that matters may be the second one.
fn on_start() { this.yaw = 0.0; this.finger = (); }
fn on_update(dt) {
    let now = ();
    for t in touches() { if this.finger == () || t.id == this.finger.id { now = t; break; } }
    if now != () && this.finger != () { this.yaw -= (now.x - this.finger.x) * screen_size().aspect * 180.0; }
    this.finger = now;
    let a = axis("move");
    let r = this.yaw * PI() / 180.0;
    set_rotation(this.id, 0.0, this.yaw, 0.0);
    set_velocity(this.id, (a.x * cos(r) - a.y * sin(r)) * 4.0, velocity(this.id).y, (0.0 - a.x * sin(r) - a.y * cos(r)) * 4.0);
}
```
```rust
// Cinema camera: shakes on jump, zooms in on the treasure and changes scene with a fade.
fn on_update(dt) { if just_pressed("jump") && grounded(this.id) { impulse(this.id, 0, 6, 0); shake(0.3, 0.25); } }
fn on_collision(other) {
    if other == "treasure" { camera_zoom(1.6, 0.8); camera_to("treasure_cam", 1.0); fade_screen("#000000", 1.0, 1.5); after(1.6, "next"); }
}
fn next() { load_scene("level2"); }   // in level2: fade_screen("#000000", 0.0, 0.8) or camera_rig with fade_in
```
```rust
// Camera rail: an opening shot that tours the level and only then lets the player go.
fn on_start() { play_rail("tour"); after(6.0, "begin"); }
fn on_tap() { stop_rail(); }   // a tap skips the opening
fn begin() { set_var("state", "play"); }
```
```rust
// Network: nothing blocks the game; the answer arrives on the next step. JSON becomes a map by itself.
fn on_start() {
    this.board = http_get("https://api.example.com/leaderboard", #{"Authorization": "Bearer " + load("token", "")});
    this.room = ws_connect("wss://game.example.com/room");   // reconnects by itself if it drops; closes when the scene changes
}
fn on_http(request, status, body) {
    if request == this.board && status == 200 { set_text("leader", body.top[0].name); }
    if status == 0 { log("no internet: " + body); }   // 0 = did not reach the server
}
// Save in the cloud: PUT replaces it, PATCH changes some fields, DELETE erases it. Same on_http answer.
fn save_online() {
    let auth = #{"Authorization": "Bearer " + load("token", "")};
    this.saving = http_put("https://api.example.com/saves/" + load("player_id", ""), #{coins: get_var("coins"), level: 3}, auth);
    // http_patch(url, #{coins: 12}, auth)   http_delete(url, auth)
}
fn on_update(dt) {
    // Car position in 12 bytes (blob), 20 times per second.
    this.sent = (this.sent ?? 0.0) + dt;
    if ws_connected(this.room) && this.sent >= 0.05 {
        this.sent = 0.0;
        let p = position(this.id); let b = blob(12);
        b.write_le(0, 4, p.x); b.write_le(4, 4, p.y); b.write_le(8, 4, p.z);
        ws_send(this.room, b);
    }
}
fn on_ws(c, kind, data) {
    if kind == "message" && type_of(data) == "map" && data.kind == "joined" { log(data.name + " joined the room"); }
    if kind == "error" { log("dropped, trying again: " + data); }
}
```
```rust
// Game data: data/items.json (list with id) and data/groups.json (object: each key is an id).
// Daily reward: once per calendar day, bigger for each day in a row.
fn on_start() {
    let item = data("items", "item_07");          // () if the id does not exist
    set_text("name", item.name + " - " + data("groups", item.group).name);
    let last = load("last_reward", 0);
    let days = if last == 0 { 1 } else { days_between(last, now()) };
    if days >= 1 {
        let streak = if days == 1 { load("streak", 0) + 1 } else { 1 };
        save("streak", streak);
        save("last_reward", now());
        set_var("reward", 10 + 5 * streak);
    }
    let end = time_at(2026, 12, 31, 23, 59);           // end of an event, in the device's time
    set_text("event", `${(end - now()) / 3600} hours left`);
}
```
```rust
// Save from the old version of the app (another engine, same store id): read it once on the first start.
// The app's own data folder: Android files (and its external files folder), iPhone Documents. Both stay when the
// store updates the app. On the computer and in run: put a copy in the project's .forja/app_files/ to test
// (in run, delete_app_file leaves it there).
fn on_start() {
    if load("migrated", false) { return; }
    let text = read_app_file("progress.json");          // () if there is no such file
    if text != () {
        let old = parse_json(text);                      // () if it is not valid JSON
        if old != () { save("coins", old.coins); save("level", old.level); }
        delete_app_file("progress.json");
    }
    save("migrated", true);
}
```
```rust
// Phone services: rewarded ad, store and login. On the computer and in run, test mode answers
// (the ad gives the reward, the store approves, a test player); in run, bot_ad and bot_purchase pick another answer.
fn on_start() {
    set_audience(load("age_group", "child"));        // "adult", "teen" or "child", from the age the player told; before any ad
    set_var("lives", remote("lives", 3));            // remote config, with the default from forja.json
    show_ad("banner", "top");                        // does nothing for a player who owns the product "no_ads"
    track("menu_opened", #{level: get_var("level", 1)});
}
fn on_tap() { if ad_ready("rewarded") { show_ad("rewarded"); } }
fn on_ad(kind, result) {                             // the game was standing still while the ad was on the screen
    if kind == "rewarded" && result == "rewarded" { set_var("lives", get_var("lives", 0) + 1); }
    // Small values of the phone's preferences (Unity's PlayerPrefs), with their type: number, text, true or false.
    // On the computer and in run: a copy of the phone's file (.xml or .plist), or a .json map, in .forja/app_prefs/.
    let level = read_app_pref("Level");                 // () if there is no such name
    if level != () { save("level", level); }
}
fn on_purchase(id, result) {
    if id == "coins_100" && result == "ok" { save("coins", load("coins", 0) + 100); }   // also a payment that came days later
    if result == "pending" { set_text("shop_note", "@shop.pending"); }                  // cash, or a parent has to approve
}
fn on_restore(ids) { set_text("shop_note", if ids == () { "@shop.no_answer" } else if ids.is_empty() { "@shop.nothing" } else { "@shop.back" }); }
// Options menu: the privacy button only where the player has the right to change the choice.
fn open_options() { set_visible("privacy_button", ad_privacy_needed()); }
fn privacy_tapped() { show_ad_privacy(); }
fn on_login(player) { set_text("name", if player == () { "Sign in" } else { player.name }); }
```
```rust
// Your game's server checks the player and the purchase. The token comes only in on_login (never save() it;
// login_token() asks for a fresh one) and the receipt in on_receipt, right before on_purchase. In test mode they are
// fake, with test: true, so the server can tell them apart.
fn server() { "https://api.example.com" }
fn on_login(player) {
    if player == () { return; }
    let token = player.id_token ?? player.server_auth_code ?? player.identity_token;
    this.auth = http_post(server() + "/login", #{provider: player.provider, token: token, code: player.authorization_code, nonce: player.nonce});
}
fn on_receipt(id, receipt) {
    this.check = http_post(server() + "/purchases", #{product: id, receipt: receipt}, #{"Authorization": "Bearer " + load("session", "")});
    this.product = id;
    this.receipt = receipt;
}
fn on_http(request, status, body) {
    if request == this.auth && status == 200 { save("session", body.session); }   // the server's own session, not the token
    // Approved: give the coins and confirm in the store (Google Play refunds what is not confirmed in 3 days).
    if request == this.check && status == 200 && body.valid { save("coins", load("coins", 0) + 100); finish_purchase(this.product, this.receipt); }
}
```
```rust
// Extra file pack (android.asset_packs, mode on_demand): downloads the big level, shows the progress and opens it
// when it arrives. On the computer and in run the download is simulated; bot_pack("level2", 2.0) makes it take 2 seconds.
fn on_start() { pack_load("level2"); }
fn on_update(dt) {
    let p = pack_state("level2");
    set_text("loading", `downloading ${(p.progress * 100.0).to_int()}%`);
}
fn on_pack(name, state) {
    if state == "ready" { load_scene("level2"); }
    else if pack_state("level2").error.starts_with("no_internet") { set_text("loading", "@pack.no_internet"); }   // compare by the code
    else { set_text("loading", "@pack.failed"); }
}
fn on_tap() { pack_load("level2"); }
// When leaving the level for good: pack_unload("level2") frees the space on the device.
```
```rust
// Cinema shots: cuts between ready-made shots and shows the curve in slow motion.
fn on_start() { camera_shot("car", "chase"); after(4.0, "side"); after(7.0, "high"); after(10.0, "replay"); }
fn side() { camera_shot("car", "side"); }
fn high() { camera_shot("car", "top", 1.0, #{height: 22}); }
fn replay() { camera_shot("car", "low"); set_time_scale(0.3); after(1.5, "normal"); }
fn normal() { set_time_scale(1.0); camera_shot("car", "chase", 0.8); }
```
```rust
// Heavy impact and auto director: the camera cuts by itself and goes slow motion when the police car scrapes by.
fn on_start() { camera_director("car", #{shots: ["chase", "side", "low", "top"], min: 2.0, max: 4.0, rivals: ["police1"]}); }
fn on_collision(other) { if has_tag(other, "wall") { shake("crash"); hit_stop(0.08); } }
fn blow_up() { shake("explosion"); camera_focus("tank"); }
```
```rust
// Light and look: night falls on entering the cave, torches flicker and the menu lowers the quality.
fn on_collision(other) {
    if other == "cave" { set_visual("night"); light_flicker("torch", 0.4, 3); }
    if other == "exit" { set_visual("sunset"); light_flicker("lamp", 0.9, 1.5, "broken"); }
}
fn on_update(dt) { if time_of_day() > 19 && time_of_day() < 19.1 { log("night fell"); } }
fn low_quality() { set_quality("low"); set_render_scale(0.75); }
```
```rust
// Particles: a torch with steady fire, dust on landing and a one-off explosion on the enemy.
fn on_start() { set_emitter("torch", "fire"); }
fn on_collision(other) {
    if has_tag(other, "ground") { emit(this.id, "dust"); }
    if has_tag(other, "enemy") { emit(other, "explosion"); emitter_on("torch", false); }
}
// Shot: a flash at the gun and an impact where it hit; strong wind carries smoke, leaves and snow sideways.
fn shoot(target) { emit("gun", "flash"); emit(target, "impact"); }
fn storm() { set_wind(6, 0, 1); set_emitter("sky", "snow"); }
```
```rust
// Animation: a coin pulsing forever, a door that opens in sequence and a light that turns on slowly.
fn on_start() {
    tween("coin", "scale", 1.3, 0.4, #{curve: "in_out", repeat: 0, yoyo: true});
    sequence("door", [#{field: "scale", to: [1.1, 1.1, 1.1], secs: 0.15, curve: "back"}, #{wait: 0.2},
        [#{field: "position", to: [0, 4, 0], secs: 1, curve: "out"}, #{field: "alpha", to: 0.0, secs: 1}]]);
    light_to("lantern", 80000, 2.0, "elastic"); color_to("lantern", "#ffb347", 2.0);
}
fn on_tween_end(name) { if name == "sequence" { play_timeline("camera"); } }   // camera with the timeline component
```
```rust
// Languages: texts in languages/<code>.json.
fn on_start() { set_text("title", t("level.n", #{n: 3})); }
```
```rust
// Vehicle changed by the script: wheels, force, per-wheel brake, dashboard. Two wheels in line: vehicle with balance 45.
fn on_start() { this.boost = 3.0; set_wheel(this.id, "all", #{radius: 0.42, camber: -6}); }
fn on_update(dt) {
    let a = axis("steer");
    drive(this.id, a.y, a.x, 0);
    set_wheel(this.id, "rear", #{brake: if pressed("brake") { 1 } else { 0 }});           // rear only: the back slides out
    let more = pressed("turbo") && this.boost > 0.0;                                     // timed push
    if more { this.boost -= dt; }
    set_vehicle(this.id, #{engine_force: if more { 15000 } else { 9000 }});
    let p = vehicle_info(this.id);                                                        // rpm, gear, slip, wheels, pressure, throttle
    set_text("gear", p.gear.to_string()); set_bar("rpm", p.rpm / 7000.0);
}
// Get on and off anything: physics goes away, it becomes a child; later it lets go and physics comes back.
fn get_on() { set_physics("person", false); set_parent("person", this.id); set_position("person", 0, 1, 0); }
fn get_off() { set_parent("person", ""); set_physics("person", true); }
// A model part by its name in the file.
fn open() { set_part(this.id, "door", #{rotation: [0, 65, 0], secs: 0.5}); }
```

In a function of yours, `this` exists only if you call `this.my_function()`; when calling `my_function()`, pass `this.id` as an argument. Functions scheduled with `after` and `every` already get `this`. Loose variables outside functions are not seen; constants are, as `global::NAME`.

{{FUNCOES}}
Names you cannot use for functions and variables (reserved): spawn, go, goto, sync, async, await, yield, thread, var, static, shared, with, is, new, match, case, default, void, null, nil, public, protected, super, use, package.
Integer divided by integer drops the decimals: write `a / 3.0`. `()` means "no value".
