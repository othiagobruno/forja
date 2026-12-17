# Atalhos do dia a dia. Ex.: make dev (tela inicial) | make dev P=projects/ilha | make dev-arquivos | make check | make leve
# Sem P abre na tela inicial (escolher projeto). Ex.: make dev P=projects/ilha
P ?=

.PHONY: dev dev-arquivos check app leve

dev:            ## abre o editor e reabre sozinho a cada commit novo
	@./scripts/dev.sh $(P)

dev-arquivos:   ## reabre a cada arquivo salvo
	@./scripts/dev.sh $(P) --arquivos

check:          ## check + test + clippy (obrigatorio antes do push)
	@./scripts/check.sh

app:            ## gera dist/Forja.app
	@./scripts/make-app.sh

leve:           ## mede CPU e memoria do editor parado e do jogo (docs/LEVE.md)
	@./scripts/leve.sh
