# Conta da Apple e assinatura do iPhone

Para o jogo rodar num iPhone de verdade e ir para o TestFlight, ele precisa ser assinado com o seu
**time da Apple**. O Forja gera o projeto do Xcode e assina sozinho; você só liga a conta uma vez.
Leva uns 15 minutos.

## O que você precisa
- Conta no **Apple Developer Program** (paga, anual). Se você já publica jogos na App Store, já tem.
- Xcode instalado (o Forja confere em **Preparar o computador**).

## 1. Ligar a conta no Xcode
1. Abra o **Xcode › Settings › Accounts**.
2. Clique em **+** › **Apple ID** e entre com a conta do Apple Developer.
3. Selecione o time e confira se aparece **Role: Admin** ou **App Manager**.

## 2. Descobrir o Team ID
1. Entre em [developer.apple.com/account](https://developer.apple.com/account) › **Membership details**.
2. Copie o **Team ID** (10 letras e números, como `AB12CD34EF`).
3. No Forja: **Configurações do projeto › Assinatura › iPhone › Time da Apple** e cole o Team ID.
   Ele não é segredo; fica no `forja.json`.

## 3. Preparar o iPhone (só para rodar direto do Mac)
1. Ligue o iPhone no Mac pelo cabo e toque em **Confiar** no iPhone.
2. No iPhone: **Ajustes › Privacidade e Segurança › Modo de Desenvolvedor › ligar**. O iPhone reinicia;
   confirme ligar.
3. Na primeira vez que o Forja instalar, o Xcode registra o aparelho no seu time automaticamente.

## 4. Criar o app no App Store Connect (para o TestFlight)
1. Entre no [App Store Connect](https://appstoreconnect.apple.com) › **Apps** › **+** › **Novo app**.
2. Plataforma iOS, nome do jogo, idioma, e o **ID do pacote** igual ao do projeto
   (por exemplo, `com.estudio.meujogo`). Se ele não aparecer na lista, gere uma vez pelo Forja
   (**Gerar app › iPhone para a loja**): o Xcode registra o id.
3. Em **TestFlight › Teste interno**, adicione você e o time como testadores.

## 5. Chave da API do App Store Connect (para o Forja enviar ao TestFlight sozinho)
1. No App Store Connect: **Usuários e acesso › Integrações › App Store Connect API › Chaves da equipe**.
2. **Gerar chave**, nome "Forja", acesso **App Manager**.
3. Anote o **Issuer ID** e o **Key ID**, e baixe o arquivo **`.p8`**. Ele só pode ser baixado
   **uma vez**: guarde numa pasta fora do projeto, com cópia de segurança.
4. No Forja: **Configurações do projeto › Assinatura › iPhone › Envio ao TestFlight**: escolha o
   `.p8` e cole os dois ids. O arquivo não vai para o `forja.json`, só o caminho dele.

> Os nomes exatos dos campos serão confirmados quando o Mateus terminar a Etapa 0.

## Deu erro?
- "No signing certificate" ou "No account": refaça o passo 1 e abra o Xcode uma vez.
- "Device not registered": ligue o iPhone pelo cabo, confirme Confiar e o Modo de Desenvolvedor, e gere de novo.
- Envio ao TestFlight recusado por versão repetida: aumente o número do build em **Configurações do projeto**.
