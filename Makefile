# Atalhos do dia a dia. Ex.: make dev (tela inicial) | make dev P=projects/ilha | make dev-hot | make dev-arquivos | make check | make leve
# Sem P abre na tela inicial (escolher projeto). Ex.: make dev P=projects/ilha
P ?=

.PHONY: dev dev-hot dev-commits dev-arquivos check app leve

dev:            ## abre o editor e reabre com commit novo, 15 s depois do ultimo (volta no mesmo projeto e camera)
	@./scripts/dev.sh $(P)

dev-arquivos:   ## reabre ~3 s depois de qualquer arquivo salvo (so quando voce mesmo edita)
	@./scripts/dev.sh $(P) --arquivos

dev-commits: dev

dev-hot:        ## troca o codigo na janela aberta, sem reabrir (hot patch; compila so em target/hot)
	@./scripts/dev-hot.sh $(P)

check:          ## check + test + clippy (obrigatorio antes do push)
	@./scripts/check.sh

app:            ## gera dist/Forja.app
	@./scripts/make-app.sh

leve:           ## mede CPU e memoria do editor parado e do jogo (docs/LEVE.md)
	@./scripts/leve.sh
