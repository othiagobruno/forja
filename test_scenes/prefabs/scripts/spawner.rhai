// Makes coins from the prefab file, hands one back and takes it again a few frames later (reused, not rebuilt),
// and copies the old hidden template.
fn on_start() {
    set_var("made", create("coin", -3.0, 1.0, 2.0));
    set_var("first", take("coin", 3.0, 1.0, 2.0));
    set_var("old", create("star", 0.0, 3.0, 2.0));
    set_var("frame", 0);
}

fn on_update(dt) {
    let f = get_var("frame") + 1;
    set_var("frame", f);
    if f == 5 { give_back(get_var("first")); }
    if f == 10 { set_var("same", take("coin", 3.0, 2.0, 2.0) == get_var("first")); }
}
