// Every 2 seconds, one frame much slower than the goal (16.6 ms): a spike the tab marks. Under the 2 million
// operations a call may take (script.rs), or the engine stops it.
fn on_start() { this.next = 2.0; }
fn on_update(dt) {
    if time() < this.next { return; }
    this.next += 2.0;
    let s = 0.0;
    for i in 0..250000 { s += (i % 11).to_float(); }
    set_var("spikes", get_var("spikes", 0) + 1);
}
