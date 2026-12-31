# Armada Atena: Eco das Estrelas

*Armada Atena: Echo of Stars*

Jogo de estratégia espacial com batalha automática. Você monta uma frota em volta da nave-mãe, escolhe posições, armas e escudos, e assiste à luta, que dura até 1 minuto. Vence quem destruir a nave-mãe rival.

**Objetivo:** reacender os 9 Faróis na campanha e provar na Arena que é o melhor comandante.

## Princípios

- Dinheiro real só compra aparência: nunca poder, velocidade ou moeda do jogo.
- Sem anúncios e sem sorteio pago.
- Vence a melhor estratégia: a batalha não tem sorteio.
- Poucas regras, muitas combinações.

## Estado do projeto

Existem a documentação, o motor de referência em JavaScript, o protótipo, o esquema do banco e os dados da campanha. **Ainda não há código em Rust nem projeto Godot.** A primeira tarefa é a M1 (parte 19 da especificação técnica).

## Tecnologia

| Parte | Escolha |
| --- | --- |
| Motor e servidor | Rust |
| Jogo (PC e Android) | Godot 4 |
| Banco de dados | PostgreSQL 16 |
| Comunicação | API HTTP com JSON |

A batalha é calculada só no servidor; o jogo apenas desenha os eventos recebidos.

## Estrutura

Todo o material de planejamento está em [`doc_dev/planejamento_inicial/`](doc_dev/planejamento_inicial/):

| Caminho | Conteúdo |
| --- | --- |
| [`docs/1_jogo_e_regras.md`](doc_dev/planejamento_inicial/docs/1_jogo_e_regras.md) | Regras do jogo (mandam sobre tudo) |
| [`docs/2_negocio_e_mercado.md`](doc_dev/planejamento_inicial/docs/2_negocio_e_mercado.md) | Receita, mercado, leis e lojas |
| [`docs/3_desenvolvimento_e_decisoes.md`](doc_dev/planejamento_inicial/docs/3_desenvolvimento_e_decisoes.md) | Tecnologia, equilíbrio, decisões e roteiro |
| [`docs/4_especificacao_tecnica.md`](doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md) | Como construir e lista de tarefas |
| [`docs/5_historia_modos_e_lobby.md`](doc_dev/planejamento_inicial/docs/5_historia_modos_e_lobby.md) | História, modos, avanço e telas |
| `referencia/` | Motor oficial, simulador, gerador de casos e protótipo 12 |
| `motor/` | Números do jogo e 200 batalhas de teste |
| `servidor/` | Migração do banco e conteúdo da campanha |

## Protótipo

Abra `doc_dev/planejamento_inicial/referencia/prototipo_12.html` no navegador. O 3D precisa de internet; sem ela, há um mapa 2D.

## Referência em JavaScript

Requer Node.js. Rode dentro de `doc_dev/planejamento_inicial/`:

```sh
# Gerar as constantes do jogo
node referencia/gerar_casos_de_teste.js constantes > motor/constantes.json

# Gerar 5.000 casos de teste
node referencia/gerar_casos_de_teste.js 5000 > casos.jsonl

# Medir o equilíbrio
node referencia/simulador_de_equilibrio.js 2000
```

## Roteiro

1. Protótipo em uma página (pronto)
2. Validar a diversão com 5 a 10 pessoas
3. Motor em Rust
4. Servidor
5. Jogo em Godot
6. Ranking real
7. Teste fechado
8. Lançamento

As fases 2 e 3 podem andar juntas.

## Fluxo de trabalho (Git Flow)

| Branch | Uso |
| --- | --- |
| `main` | Versões publicadas, com tag |
| `develop` | Integração do desenvolvimento |
| `feature/*` | Uma tarefa por branch, saindo de `develop` |
| `release/*` | Preparação de versão, indo para `main` e `develop` |
| `hotfix/*` | Correção urgente, saindo de `main` |
