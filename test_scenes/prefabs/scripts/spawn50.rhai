// Makes 50 copies of the coin template a second, in a grid, and gives the oldest back when there are more than 200.
fn on_start() { this.t = 0.0; this.n = 0; this.made = []; }
fn on_update(dt) {
    this.t += dt;
    let want = (this.t * 50.0).to_int();
    let made = this.made;
    while this.n < want {
        let i = this.n % 400;
        made.push(create("coin", (i % 20).to_float() * 0.9 - 8.55, 1.0, (i / 20).to_float() * -0.9));
        this.n += 1;
        if made.len() > 200 { give_back(made.shift()); }
    }
    this.made = made;
}
