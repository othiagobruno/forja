// Every 2 seconds, one frame much slower than the goal (16.6 ms): a spike the tab marks. Putting a long list in order is
// heavy work for the engine and few operations for the script, which may use 2 million in a call (script.rs).
fn on_start() { this.next = 2.0; }
fn on_update(dt) {
    if time() < this.next { return; }
    this.next += 2.0;
    let mixed = [];
    for i in 0..8000 { mixed.push(i * 7919 % 8009); }
    for i in 0..70 { let list = mixed; list.sort(); }
    set_var("spikes", get_var("spikes", 0) + 1);
}
