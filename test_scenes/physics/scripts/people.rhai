// Hits "hero" in the chest at 1 s (falls as a ragdoll), gets up at 4 s. "other" stays animated all along.
// fell: how low the character went (its position follows the pelvis); up: back on its feet after getting up.
fn on_start() { set_var("fell", 99.0); set_var("was_ragdoll", false); set_var("up", -99.0); set_var("other_ragdoll", false); }
fn on_update(dt) {
    let t = time();
    if t > 1.0 && !get_var("hit", false) { set_var("hit", true); ragdoll_hit("hero", "chest", 0, 20, -90); }
    if t > 4.0 && !get_var("rose", false) { set_var("rose", true); ragdoll("hero", false); }
    let y = position("hero").y;
    if t > 1.0 && t < 4.0 {
        if is_ragdoll("hero") { set_var("was_ragdoll", true); }
        if y < get_var("fell") { set_var("fell", y); }
    }
    if t > 5.0 { set_var("up", y); set_var("still_ragdoll", is_ragdoll("hero")); }
    if is_ragdoll("other") { set_var("other_ragdoll", true); }
}
