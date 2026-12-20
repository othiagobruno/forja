// Moves what holds the chains of spring_bones: one head goes from side to side, a cart runs and brakes, and after 4 s
// the wind blows. At 6 s every chain of the head that stands still gets a push.
fn on_update(dt) {
    let t = time();
    set_position("goes", 0.35 * sin(t * 5.0), 0, 0);
    // The cart runs for 1 s and brakes at once, back and forth.
    let part = t % 4.0;
    let x = if part < 1.0 { part } else if part < 2.0 { 1.0 } else if part < 3.0 { 3.0 - part } else { 0.0 };
    set_position("cart", -1.0 + 2.0 * x, 0.2, -1.4);
    if t > 4.0 && !get_var("windy", false) { set_var("windy", true); set_wind(0, 0, 6); }
    if t > 6.0 && !get_var("pushed", false) { set_var("pushed", true); set_spring("still", "*", #{push: [0, 4, 0], stiffness: 0.2}); }
}
