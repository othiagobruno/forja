// Ten ragdolls fall at once (component active); after 3 s all of them are on the floor and none went through it.
fn on_start() { set_var("lowest", 99.0); }
fn on_update(dt) {
    if time() < 3.0 { return; }
    let n = 0;
    for p in find_tag("person") {
        if is_ragdoll(p) { n += 1; }
        let y = position(p).y;
        if y < get_var("lowest") { set_var("lowest", y); }
    }
    set_var("ragdolls", n);
}
