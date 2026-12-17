fn on_start() { this.t = 0.0; play_music("sounds/calma.ogg", #{secs: 0.5, bpm: 100}); channel_volume("voz", 0.3); }
fn on_update(dt) {
    let antes = this.t; this.t += dt;
    if this.t > 3.0 && antes <= 3.0 { set_var("primeira", music_info().file); play_music("sounds/agitada.ogg", #{secs: 2, bpm: 120}); }
    // Pedir a mesma de novo nao recomeca.
    if this.t > 5.5 { play_music("sounds/agitada.ogg", #{secs: 2, bpm: 120}); }
    if this.t > 6.0 && antes <= 6.0 { set_var("em6", music_info().position); channel_volume("musica", 0.3, 0.5); }
    if this.t > 8.0 && antes <= 8.0 { channel_volume("musica", 1.0, 0.5); }
    if this.t > 10.0 { load_scene("outra"); }
}
