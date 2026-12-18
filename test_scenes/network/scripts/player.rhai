// One player of the network proof. Run two copies a second apart with `forja room-server` on (scripts/proof-network.sh).
// The first one in is the host: it moves the ball; the other takes the ball after 3 s.
fn on_start() {
    this.t = 0.0; this.adds = 0; this.other = ""; this.last = (); this.jumps = 0; this.stops = 0; this.steps = 0;
    net_simulate(150, 0.02);
    net_join("ws://127.0.0.1:7777/", "proof");
}
fn on_net(kind, data) {
    if kind == "joined" { this.hero = net_spawn("hero", 0, 1, if net_is_host() { 0 } else { 3 }); }
    if kind == "spawned" { this.other = data.id; }
    if kind == "var" { set_text("count_text", `${data.value}`); }
}
fn on_update(dt) {
    this.t += dt;
    if !net_joined() { return; }
    if net_peers().len() > get_var("peers_seen", 0) { set_var("peers_seen", net_peers().len()); }
    set_var("ping", net_ping());
    // Shared counter: each one adds 5 times, the server adds, both see 10.
    if this.adds < 5 && this.t > 2.0 + this.adds * 0.5 { net_add("count", 1); this.adds += 1; }
    set_var("count", net_get("count"));
    if !net_is_host() && this.t > 3.0 && net_owner("ball") != net_me() && !get_var("took", false) { net_take("ball"); set_var("took", true); }
    if net_mine("ball") { if net_is_host() { set_position("ball", 3.0 + 3.0 * cos(this.t), 1, 3.0 * sin(this.t)); } else { set_position("ball", 3, 4, 3); } }
    // The other player's hero, drawn from the network: steady speed, no jumps, no stops (between 4 and 8 s).
    if this.other != "" && exists(this.other) {
        let p = position(this.other);
        if type_of(this.last) == "map" && this.t > 4.0 && this.t < 8.0 {
            let v = sqrt((p.x - this.last.x) ** 2 + (p.z - this.last.z) ** 2) / dt;
            this.steps += 1;
            if v > 4.0 { this.jumps += 1; }
            if v < 0.8 { this.stops += 1; }
        }
        this.last = p;
    }
    set_var("remote_jumps", if this.steps > 100 { this.jumps } else { -1 });
    set_var("remote_stops", if this.steps > 100 { this.stops } else { -1 });
}
