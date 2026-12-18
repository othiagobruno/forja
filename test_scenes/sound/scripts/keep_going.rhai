// A musica da cena anterior segue daqui.
fn on_start() { set_var("seguiu", music_info().position); }
fn on_update(dt) { set_var("segue", music_info().playing); }
