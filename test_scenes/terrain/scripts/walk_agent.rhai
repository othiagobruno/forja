// Conta uma vez quem alcancou o alvo e quem ficou sem caminho.
fn on_arrive() { if this.chegou != true { this.chegou = true; set_var("chegaram", get_var("chegaram", 0) + 1); } }
fn on_no_path() { set_var("sem_caminho", get_var("sem_caminho", 0) + 1); }
