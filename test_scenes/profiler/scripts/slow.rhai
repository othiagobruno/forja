// Slow on purpose: a heavy loop every frame. The Performance tab must put this file first.
fn on_update(dt) {
    let s = 0.0;
    for i in 0..15000 { s += (i * 7 % 13).to_float() * 0.5; }
    this.s = s;
}
