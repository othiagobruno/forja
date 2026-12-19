// Painel que corta (clip), lista de lado, set_size, ui_to com size e texto com caixa.
fn on_start() {
    set_size("grow", 200, 60);
    ui_to("bar", #{ size: [300, 16] }, 0.2);
    let items = [];
    for i in 0..20 { items.push(#{ name: "Car " + i }); }
    set_list("cars", items);
}

fn on_update(dt) {
    if just_pressed("half") { set_var("half", get_var("half", 0) + 1); }
    if just_pressed("grow") { set_var("grow", get_var("grow", 0) + 1); }
    let t = list_tapped("cars");
    if t >= 0 { set_var("tapped", t); }
}
