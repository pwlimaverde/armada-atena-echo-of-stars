-- Limites que protegem o disco: contagem de lutas sem prêmio por dia e apagar as antigas.
-- As contagens ficam no jogador porque as lutas contadas podem já ter sido apagadas.
ALTER TABLE jogador
  ADD COLUMN treinos        integer NOT NULL DEFAULT 0 CHECK (treinos >= 0),     -- desde sempre: varia o rival do treino
  ADD COLUMN sem_premio     integer NOT NULL DEFAULT 0 CHECK (sem_premio >= 0),  -- treinos, lições e missões em sem_premio_dia
  ADD COLUMN sem_premio_dia date;                                                -- dia no horário de Brasília

UPDATE jogador SET treinos = t.total
FROM (SELECT atacante_id, count(*) AS total FROM batalha WHERE tipo = 'treino' GROUP BY atacante_id) AS t
WHERE t.atacante_id = jogador.id;

-- As que podem ser apagadas: nenhuma pagou.
CREATE INDEX batalha_sem_premio ON batalha (atacante_id, criada_em DESC)
  WHERE tipo IN ('treino', 'licao', 'missao') AND xp_ganho = 0 AND moedas_ganhas = 0;

-- Conta as contas novas do dia.
CREATE INDEX jogador_criado_em ON jogador (criado_em);
