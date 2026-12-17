# Atalhos do dia a dia. Ex.: make dev (tela inicial) | make dev P=projects/ilha | make dev-commits | make check | make leve
# Sem P abre na tela inicial (escolher projeto). Ex.: make dev P=projects/ilha
P ?=

.PHONY: dev dev-commits dev-arquivos check app leve

dev:            ## abre o editor e reabre ~3 s depois de salvar codigo (volta no mesmo projeto e camera)
	@./scripts/dev.sh $(P)

dev-commits:    ## so reabre com commit novo, depois de 60 s sem outro (mais calmo)
	@./scripts/dev.sh $(P) --commits

dev-arquivos: dev

check:          ## check + test + clippy (obrigatorio antes do push)
	@./scripts/check.sh

app:            ## gera dist/Forja.app
	@./scripts/make-app.sh

leve:           ## mede CPU e memoria do editor parado e do jogo (docs/LEVE.md)
	@./scripts/leve.sh
