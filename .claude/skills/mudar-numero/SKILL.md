---
name: mudar-numero
description: Avalia e aplica mudança de número do jogo (vida, dano, alcance, custo, bônus, condição do mês), com simulação de equilíbrio e comparação com as metas. Use quando pedirem ajuste de balanceamento ou alteração em constantes.json.
---

# Mudar um número

Só o Paulo aprova mudança de número. Sem aprovação, o resultado é uma proposta com medidas.

1. **Copie** `doc_dev/planejamento_inicial/referencia/` para uma pasta temporária. Teste lá: `doc_dev/` não se edita.
2. **Meça antes e depois**, com a mesma quantidade:

   ```sh
   node simulador_de_equilibrio.js 2000
   ```

3. **Compare** com as "Metas para uma mudança ser aceita" e a tabela da parte 09 de `doc_dev/planejamento_inicial/docs/3_desenvolvimento_e_decisoes.md`. Veja também "Ideias já testadas e recusadas", na parte 10. Com menos de 2.000 batalhas, o ruído passa das metas: não conclua nada.
4. **Lições e missões.** Confira se só a resposta certa vence nas lições e se a dificuldade das missões continua na meta. Se não houver como rodar isso, diga que não foi conferido.
5. **Entregue** a tabela de antes e depois, as metas quebradas e uma recomendação.

## Depois da aprovação

- A referência vigente está em `doc_dev/`, que é só leitura. Pergunte ao Paulo onde a referência alterada passa a morar. Essa decisão ainda não existe (issue DEC5).
- Gere `constantes.json` pelo gerador, nunca à mão, e siga `motor-aceite`. O CI compara o arquivo do motor com a referência de `doc_dev/`: ajuste essa conferência no mesmo PR.
- No banco, número novo é linha nova em `motor_versao`. As lutas antigas mantêm a versão delas.
- Registre a decisão no Histórico de `docs/arquitetura.md`.
