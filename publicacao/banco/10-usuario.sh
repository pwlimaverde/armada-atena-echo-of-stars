#!/usr/bin/env bash
# Cria o usuário do servidor, "armada_api": sem superpoder, dono só do banco do jogo.
# Roda dentro do contêiner do banco: sozinho, quando o volume nasce, e a cada publicação,
# pelo publicar.sh, o que também converte o banco que era do administrador. Pode repetir.
set -euo pipefail
: "${SENHA_API:?defina SENHA_API}"

psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -qAtX -v ON_ERROR_STOP=1 --single-transaction -f - <<'SQL'
-- O dono do banco é o usuário do servidor: nada criado por ele pode ser chamado aqui.
SET search_path = pg_catalog;
\getenv senha SENHA_API
SET lock_timeout = '10s';
SELECT 'CREATE ROLE armada_api' WHERE to_regrole('armada_api') IS NULL \gexec
ALTER ROLE armada_api LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  CONNECTION LIMIT 20 PASSWORD :'senha';
ALTER ROLE armada_api SET statement_timeout = '8s';
ALTER ROLE armada_api SET idle_in_transaction_session_timeout = '15s';
SELECT format('ALTER DATABASE %I OWNER TO armada_api', current_database()) \gexec
-- A sequência de uma coluna segue a tabela dela.
SELECT format('ALTER TABLE %s OWNER TO armada_api', oid::regclass) FROM pg_class
  WHERE relnamespace = 'public'::regnamespace AND relkind IN ('r', 'p', 'v', 'm')
    AND relowner <> 'armada_api'::regrole \gexec
SELECT format('ALTER ROUTINE %s OWNER TO armada_api', oid::regprocedure) FROM pg_proc
  WHERE pronamespace = 'public'::regnamespace AND proowner <> 'armada_api'::regrole \gexec
SQL
