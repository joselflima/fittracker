# FitTracker

FitTracker registra hidratação, sono, musculação, corrida, exames e medidas do perfil. A rotina semanal preenche a lista de exercícios ao iniciar uma sessão de musculação. Os registros são privados e os dias seguem o fuso `America/Sao_Paulo`.

## Desenvolvimento

Use Rust 1.95 ou superior, Node 22.12 ou superior, pnpm 10 e o CLI `sqlite3`.

```sh
pnpm --dir frontend install --frozen-lockfile
cargo loco db migrate
cargo loco task create_user
cargo loco start
```

Em outro terminal, rode `pnpm --dir frontend dev` e abra [FitTracker local](http://localhost:5173). O Vite encaminha `/api` ao Loco. Para servir a versão compilada pelo Loco, rode `pnpm --dir frontend build` e abra [FitTracker compilado](http://localhost:5150).

`cargo loco task create_user` pede e-mail e confirmação da senha no terminal. A senha deve ter pelo menos 12 caracteres. O banco de desenvolvimento fica em `storage/loco_development.sqlite3`.

Com Docker, rode `make up`, `make user` e abra [FitTracker no Docker](http://localhost:3100).

## Testes e comandos Loco

Escreva o teste primeiro e confirme a falha esperada. Depois da implementação, rode `make check`. Os testes de API criam bancos temporários próprios e verificam importação, isolamento entre contas, histórico e controles de treino.

```sh
pnpm --dir frontend exec playwright install chromium
make browser
```

Os testes no Chromium usam larguras de 320, 390 e 1280 px. Para alterações do esquema, gere a migração com `cargo loco generate migration <nome>`, aplique com `cargo loco db migrate` e atualize as entidades com `cargo loco db entities`. Instale `sea-orm-cli` 2.0.4 para gerar entidades. `cargo test` atualiza os tipos TypeScript em `frontend/src/bindings`.

## Importar um banco Rails

Use uma cópia consistente do banco principal do Rails. Gere a cópia com o comando `.backup` do SQLite, que inclui as transações presentes no WAL. A importação exige um banco Loco vazio e copia os sete conjuntos de registros em uma transação, mantendo IDs, vínculos, horários e hashes de senha. Entre novamente com as mesmas credenciais após a migração.

```sh
umask 077
sqlite3 storage/development.sqlite3 '.backup /tmp/fittracker-rails-backup.sqlite3'
sqlite3 /tmp/fittracker-rails-backup.sqlite3 'PRAGMA journal_mode=DELETE;'
export DATABASE_URL='sqlite://storage/loco_import.sqlite3?mode=rwc'
cargo loco db migrate
cargo loco task import_rails source:/tmp/fittracker-rails-backup.sqlite3
cargo loco start
```

A tarefa importa também a primeira versão do esquema Rails, anterior às medidas do perfil, às pausas e às fichas semanais. Ela imprime a contagem por tabela. Verifique a autenticação, o histórico e o estado de um treino em andamento na cópia. Preserve o backup e o arquivo Rails para reversão. Os bancos adicionais do Rails armazenavam cache, filas e Action Cable.

## Primeira implantação na VPS

O Compose usa um volume novo, `fittracker_loco_storage`, e o Traefik existente em `shared_net`. O serviço mantém `https://fittracker.srv1625057.hstgr.cloud` e `/up`. A variável de repositório `FITTRACKER_LOCO_DEPLOY_ENABLED` habilita o job SSH após a primeira implantação.

1. Antes da janela de manutenção, valide a importação com uma cópia consistente. Na VPS, em `/docker/fittracker`, guarde o Compose Rails como `compose.rails.yaml`, o arquivo `.env` com acesso restrito e a revisão que consta em `deployed-revision`. Construa a imagem `fittracker:<SHA>` da revisão Loco validada.
2. Instale o novo `compose.production.yaml` ao lado da versão Rails. Acrescente `SESSION_SECRET` ao `.env` com um segredo aleatório de pelo menos 32 caracteres. Preserve o segredo do Rails para reversão.
3. Exporte `APP_REVISION` com o SHA Rails e rode `docker compose -f compose.rails.yaml stop web`. Identifique o volume Rails com `docker volume inspect fittracker_storage`. Com as escritas paradas, use `sqlite3` no host para criar um backup consistente do arquivo `production.sqlite3` dentro desse volume. Na cópia, rode `sqlite3 /caminho/backup.sqlite3 'PRAGMA journal_mode=DELETE;'` para permitir a montagem somente leitura sem arquivos auxiliares do WAL. Proteja o arquivo e dê ao UID 10001 permissão para lê-lo durante a importação.
4. Exporte `APP_REVISION` com o SHA Loco e rode os comandos abaixo. Compare as contagens da importação com as tabelas Rails antes de iniciar o serviço.

   ```sh
   docker compose -f compose.production.yaml run --rm --no-deps web --environment production db migrate
   docker compose -f compose.production.yaml run --rm --no-deps -v /caminho/backup.sqlite3:/import/rails.sqlite3:ro web --environment production task import_rails source:/import/rails.sqlite3
   docker compose -f compose.production.yaml up -d --wait
   curl -fsS https://fittracker.srv1625057.hstgr.cloud/up
   ```

5. Verifique o login com uma conta existente, o histórico e o manifesto PWA. Registre o SHA Loco em `deployed-revision`, instale o `script/deploy` em `/usr/local/sbin/fittracker-deploy` e habilite a variável do GitHub Actions. Para criar uma conta de produção, use `docker compose -f compose.production.yaml exec web /usr/app/fittracker-cli --environment production task create_user` com a revisão exportada.

Para reverter, desabilite primeiro o job de implantação, pare o serviço Loco, exporte o SHA Rails salvo e rode `docker compose -f compose.rails.yaml up -d --wait`. Mantenha ambos os volumes. Se o Loco já recebeu novos registros, reconcilie essas escritas antes da reversão.
