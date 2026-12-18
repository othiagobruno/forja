# Atalhos do dia a dia. Ex.: make dev (tela inicial) | make dev P=test_scenes/basic | make dev-arquivos | make check | make lightweight
# Sem P abre na tela inicial (escolher projeto). Ex.: make dev P=test_scenes/basic
P ?=

.PHONY: dev dev-commits dev-arquivos check app lightweight

dev:            ## abre o editor e reabre com commit novo, 15 s depois do ultimo (volta no mesmo projeto e camera)
	@./scripts/dev.sh $(P)

dev-arquivos:   ## reabre ~3 s depois de qualquer arquivo salvo (so quando voce mesmo edita)
	@./scripts/dev.sh $(P) --arquivos

dev-commits: dev

check:          ## check + test + clippy (obrigatorio antes do push)
	@./scripts/check.sh

app:            ## gera dist/Forja.app
	@./scripts/make-app.sh

lightweight:    ## mede CPU e memoria do editor parado e do jogo (docs/LIGHTWEIGHT.md)
	@./scripts/lightweight.sh
