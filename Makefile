# Atalhos do dia a dia. Ex.: make dev | make dev P=projects/outro | make dev-arquivos | make check
P ?= projects/ilha

.PHONY: dev dev-arquivos check app

dev:            ## abre o editor e reabre sozinho a cada commit novo
	@./scripts/dev.sh $(P)

dev-arquivos:   ## reabre a cada arquivo salvo
	@./scripts/dev.sh $(P) --arquivos

check:          ## check + test + clippy (obrigatorio antes do push)
	@./scripts/check.sh

app:            ## gera dist/Forja.app
	@./scripts/make-app.sh
