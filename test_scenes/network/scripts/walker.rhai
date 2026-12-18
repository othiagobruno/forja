// Each agent crosses the corridor to the other square. The first to arrive go to the far end, as in a real queue;
// on the other square they spread out.
fn on_start() {
    let p = position(this.id);
    let row = ((p.x.abs() - 14.0) / 1.5).round(); let lane = ((p.z + 2.2) / 1.1).round();
    go_to(this.id, -p.x / p.x.abs() * (14.0 + (4.0 - row) * 1.5), 0, -6.0 + lane * 3.0);
}
fn on_arrive() { set_var("arrived", get_var("arrived", 0) + 1); }
