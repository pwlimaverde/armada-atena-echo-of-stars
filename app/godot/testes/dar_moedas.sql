-- Saldo para `conferir_evolucao`, em banco de teste: 270 moedas para todas as contas, com o movimento.
WITH faltam AS (SELECT id, 270 - moedas AS valor FROM jogador WHERE moedas <> 270),
dadas AS (UPDATE jogador j SET moedas = 270 FROM faltam f WHERE j.id = f.id)
INSERT INTO movimento_moedas (jogador_id, valor, motivo, referencia)
SELECT id, valor, 'correcao', 'teste ' || now() FROM faltam;
