# Ligar a depuração USB no Android

Serve para o Forja instalar o jogo e mostrar as mudanças ao vivo no seu celular ("Ver no celular").
Leva 2 minutos e só precisa ser feito uma vez por aparelho.

## 1. Liberar as opções do desenvolvedor
1. Abra **Configurações › Sobre o telefone**.
2. Toque **7 vezes** em **Número da versão** (em alguns aparelhos fica em *Informações do software*).
3. Digite o PIN do celular se ele pedir. Aparece "Você agora é um desenvolvedor".

## 2. Ligar a depuração USB
1. Abra **Configurações › Sistema › Opções do desenvolvedor** (o caminho muda um pouco por marca;
   use a busca das Configurações e procure "Depuração USB").
2. Ligue **Depuração USB**.

## 3. Conectar ao Mac
1. Ligue o celular ao Mac com um cabo que transmite dados (alguns cabos só carregam).
2. No celular, aparece "Permitir depuração USB?". Marque **Sempre permitir deste computador** e toque em **Permitir**.
3. No Forja, abra **Ver no celular**: o aparelho aparece na lista.

## Não apareceu?
- Troque o cabo ou a porta USB.
- Desconecte, desligue e ligue de novo a Depuração USB, e conecte outra vez.
- Confira em **Preparar o computador** se o item "adb" está pronto.
- Sem cabo: use **Conectar pela rede Wi-Fi** no Forja (celular e Mac na mesma rede).
