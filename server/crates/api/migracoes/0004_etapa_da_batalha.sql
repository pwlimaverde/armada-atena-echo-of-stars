-- Lição ou missão da luta: sem isto, repetir a chave não saberia qual foi.
ALTER TABLE batalha
  ADD COLUMN etapa smallint,
  ADD CONSTRAINT batalha_etapa CHECK (CASE tipo
    WHEN 'licao' THEN etapa IS NOT NULL AND etapa BETWEEN 1 AND 6
    WHEN 'missao' THEN etapa IS NOT NULL AND etapa BETWEEN 1 AND 18
    ELSE etapa IS NULL
  END);
