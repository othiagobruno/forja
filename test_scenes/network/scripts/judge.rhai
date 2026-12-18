// Corridor judge: the closest two agents ever got, and anyone stuck for 2 s before arriving.
fn on_start() { this.ids = []; for s in ["a", "b"] { for i in 0..25 { this.ids.push(s + i); } } this.mark = #{}; this.t = 0.0; set_var("closest", 99.0); }
fn on_update(dt) {
    this.t += dt;
    let ps = [];
    for id in this.ids { ps.push(position(id)); }
    let c = get_var("closest");
    for i in 0..50 { for j in (i + 1)..50 {
        let d = sqrt((ps[i].x - ps[j].x) ** 2 + (ps[i].z - ps[j].z) ** 2);
        if d < c { c = d; }
    } }
    set_var("closest", c);
    if this.t - get_var("checked", 0.0) >= 2.0 {
        set_var("checked", this.t);
        for i in 0..50 {
            let id = this.ids[i];
            let p = ps[i];
            let was = this.mark.get(id);
            if was != () && going(id) && sqrt((p.x - was.x) ** 2 + (p.z - was.z) ** 2) < 0.1 { set_var("stuck", get_var("stuck", 0) + 1); set_var("stuck_id", id); }
            this.mark.set(id, p);
        }
    }
}
