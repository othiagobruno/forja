// Distribui as moedas a partir do molde.
fn on_start() {
    let spots = [[-3,1,0],[3,1,0],[0,1,-3],[-2,1,-9],[2,1,-9],[0,2.6,-11],[-2,1,-21],[0,1,-23],[2,1,-21],[0,1,-19]];
    for p in spots { create("coin", p[0], p[1], p[2]); }
    set_var("total", spots.len());
    set_text("score", "0 / " + spots.len());
    set_visible("message", false);
}
