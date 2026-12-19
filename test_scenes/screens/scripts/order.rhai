// Ordem de desenho pela cena, filhos do modelo de lista na ordem, set_image e ui_to com scale no texto (com e sem caixa).
fn on_start() {
    set_list("rows", [#{ n: 1 }]);
    set_image("swap", "images/solid_black.png");
    ui_to("big", #{ scale: 2 }, 0.1);
    ui_to("loose", #{ scale: 2 }, 0.1);
}
