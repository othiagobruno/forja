// Le o catalogo de data/ uma vez e mostra o item do dia, escolhido pela data do aparelho.
fn on_start() {
    let ids = data_ids("itens");
    let soma = 0;
    for id in ids { soma += data("itens", id).preco; }
    let hoje = today();
    // Mesmo item o dia todo, outro no dia seguinte.
    let id = ids[hoje.yearday % ids.len()];
    let item = data("itens", id);
    let grupo = data("grupos", item.grupo);
    let regras = data("regras_do_dia");
    set_text("titulo", "Catalogo");
    set_text("total", `${ids.len()} itens`);
    set_text("media", `preco medio ${soma / ids.len()}`);
    set_text("do_dia", `do dia: ${item.nome} (${grupo.nome})`);
    set_color("amostra", grupo.cor);
    let fim = time_at(hoje.year, 12, 31, 23, 59);
    set_text("faltam", `faltam ${days_between(now(), fim)} dias para o fim do ano`);
    set_text("hoje", `${hoje.text}, dia ${hoje.weekday} da semana`);
    set_var("itens", ids.len());
    set_var("do_dia", id);
    set_var("cor", grupo.cor);
    // Premio que cresce com os dias seguidos, ate o maximo das regras.
    let dias = days_between(time_at(hoje.year, 1, 1), now());
    if dias > regras.dias_maximo { dias = regras.dias_maximo; }
    set_var("premio", regras.premio_base + regras.premio_por_dia * dias);
    set_var("sem_item", data("itens", "nao_existe") == ());
}
