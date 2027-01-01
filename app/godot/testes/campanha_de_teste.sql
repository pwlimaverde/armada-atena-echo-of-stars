-- Prepara a conta `apelido` para `conferir_campanha`, em banco de teste. Os vencedores de cada
-- frota são os de `server/crates/api/tests/campanha.rs`. `eco` é true ou false:
-- false: nível 1, peças iniciais, campanha nova e três frotas do Bronze, com a que perde em uso;
-- true: nível 9, peças no nível 3, 17 missões vencidas e duas frotas do Ouro, nenhuma em uso.
BEGIN;
SELECT id AS conta FROM jogador WHERE apelido = :'apelido' \gset
DELETE FROM formacao WHERE jogador_id = :'conta'::uuid;
DELETE FROM missao_feita WHERE jogador_id = :'conta'::uuid;
DELETE FROM modelo_jogador WHERE jogador_id = :'conta'::uuid;
\if :eco
UPDATE jogador SET xp = 1400, eco = NULL WHERE id = :'conta'::uuid;
INSERT INTO modelo_jogador (jogador_id, peca, nivel, atributos)
SELECT :'conta'::uuid, peca, 3, 'Bml' FROM unnest(ARRAY['fi','si','ni','fc','sc','nc','fa','sa','na']) AS peca
UNION ALL
SELECT :'conta'::uuid, peca, 3, '' FROM unnest(ARRAY['br','bo','bg','ha','al','am','ab','be','m']) AS peca;
INSERT INTO missao_feita (jogador_id, missao, estrelas) SELECT :'conta'::uuid, missao, 1 FROM generate_series(1, 17) AS missao;
INSERT INTO formacao (jogador_id, rank, vaga, ativa, completa, naves, modulos) VALUES
  (:'conta'::uuid, 0, 1, true, true, '[{"p":"sa","q":"I1T","d":true},{"p":"sc","q":"C3T","d":true}]', '["bo","al","bo"]'),
  (:'conta'::uuid, 1, 1, true, true, '[{"p":"na","q":"C3T","d":true},{"p":"fc","q":"C2M","d":true},{"p":"fi","q":"I2T","d":true}]', '["ab","ab","bo","ha","bo"]'),
  (:'conta'::uuid, 2, 1, false, true, '[{"p":"nc","q":"S2M","d":true},{"p":"fc","q":"C3M","d":true},{"p":"na","q":"I2M","d":true},{"p":"ni","q":"C2M","d":true},{"p":"sc","q":"C1T","d":true}]', '["ha","am","al","bo","am","br"]'),
  (:'conta'::uuid, 2, 2, false, true, '[{"p":"nc","q":"S2M","d":true},{"p":"fc","q":"C3M","d":true},{"p":"na","q":"I2M","d":true},{"p":"ni","q":"S1M","d":true},{"p":"sc","q":"C1T","d":true}]', '["ha","am","al","bo","am","br"]');
\else
-- Já venceu a lição 1.
UPDATE jogador SET xp = 10, eco = NULL WHERE id = :'conta'::uuid;
INSERT INTO modelo_jogador (jogador_id, peca, atributos) VALUES
  (:'conta'::uuid, 'fc', 'L'), (:'conta'::uuid, 'si', 'M'), (:'conta'::uuid, 'sa', 'B'), (:'conta'::uuid, 'm', ''), (:'conta'::uuid, 'br', ''), (:'conta'::uuid, 'al', '');
INSERT INTO formacao (jogador_id, rank, vaga, ativa, completa, naves, modulos) VALUES
  (:'conta'::uuid, 0, 1, false, true, '[{"p":"si","q":"C3F","d":false},{"p":"fc","q":"C3T","d":false}]', '["al","br"]'),
  (:'conta'::uuid, 0, 2, false, true, '[{"p":"si","q":"C2M","d":true},{"p":"fc","q":"I2F","d":true}]', '["al"]'),
  (:'conta'::uuid, 0, 3, true, true, '[{"p":"sa","q":"C1M","d":false},{"p":"si","q":"C3M","d":false}]', '["al","br"]');
\endif
COMMIT;
