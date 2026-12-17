# Chave de envio do Android (para a Google Play)

A Google Play só aceita o pacote do jogo (arquivo **AAB**) assinado com uma chave sua, a **chave de
envio**. Você cria essa chave uma vez e usa em todas as versões do mesmo jogo. Leva 10 minutos.

> Se você já publica jogos na Play (como os da BrunoGames), pode já ter uma chave de envio. Use a
> mesma **só** se for o mesmo app (mesmo id do pacote). Para um jogo novo, crie uma nova.

## 1. Criar a chave
No Terminal do Mac (o Java vem com o Android Studio):

```bash
mkdir -p ~/ChavesAndroid
keytool -genkeypair -v -keystore ~/ChavesAndroid/meujogo-upload.jks \
  -keyalg RSA -keysize 2048 -validity 10000 -alias upload
```

- Ele pede uma **senha**: crie uma forte e guarde no gerenciador de senhas.
- Depois pede nome, empresa e cidade: pode preencher com os dados do estúdio.
- Troque `meujogo` pelo nome do jogo.

Se o Terminal disser que `keytool` não existe, use o do Android Studio:
`"/Applications/Android Studio.app/Contents/jbr/Contents/Home/bin/keytool"` no lugar de `keytool`.

## 2. Guardar com segurança
- **Nunca** coloque o arquivo `.jks` dentro da pasta do jogo nem no GitHub.
- Faça uma cópia de segurança do `.jks` (por exemplo, num pendrive ou num cofre na nuvem).
- Guarde no gerenciador de senhas: caminho do arquivo, senha e alias (`upload`).
- Perdeu a chave? Com a Assinatura de apps do Google Play ligada (passo 4), dá para pedir uma nova
  ao suporte da Play, mas leva dias. Melhor não perder.

## 3. Informar ao Forja
No Forja, em **Configurações do projeto › Assinatura › Android**, escolha o arquivo `.jks` e
informe o alias. A senha é pedida na hora de gerar e pode ficar guardada no Vault do OpenBot; ela não
vai para o `forja.json`.

> Os nomes exatos dos campos serão confirmados quando o Mateus terminar a Etapa 0.

## 4. Criar o app na Google Play (primeira vez)
1. Entre no [Play Console](https://play.google.com/console) › **Criar app**. Use o mesmo id do pacote
   do projeto (por exemplo, `com.estudio.meujogo`).
2. Deixe ligada a **Assinatura de apps do Google Play** (é o padrão). A Google guarda a chave final;
   a sua é só a de envio.
3. Em **Testar › Teste interno**, crie uma versão e envie o primeiro AAB gerado pelo Forja
   (**Gerar app › Android para a loja**). O primeiro envio é sempre feito à mão pelo site.
4. Em **Testadores**, adicione o seu e-mail e o do time. Abra o link de teste no celular e instale.

## 5. Anote para depois (login com Google, Etapa 4)
O login com Google vai pedir o **SHA-1** da chave. Para ver:

```bash
keytool -list -v -keystore ~/ChavesAndroid/meujogo-upload.jks -alias upload
```

Na Play, o SHA-1 da chave final fica em **Configuração › Integridade do app › Assinatura de apps**.
