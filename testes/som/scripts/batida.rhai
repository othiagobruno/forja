// Luz que pulsa com a musica: forte na batida, apagando ate a proxima.
fn on_update(dt) {
    let m = music_info();
    light_to(this.id, if m.playing { 60000.0 * (1.0 - m.beat_phase) } else { 0.0 }, 0);
    if m.file.contains("agitada") { if m.beat > get_var("batidas", 0) { set_var("batidas", m.beat); } if m.level > get_var("nivel", 0.0) { set_var("nivel", m.level); } }
}
