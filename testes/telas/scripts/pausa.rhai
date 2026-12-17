// Conta as animacoes de tela que terminaram (a de esconder no comeco e a de abrir).
fn on_tween_end(nome) { if nome == "ui" { set_var("pausa_anim", get_var("pausa_anim", 0) + 1); } }
