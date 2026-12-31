# História, modos e lobby

Armada Atena: Eco das Estrelas. O que o jogador faz, por que faz e onde encontra cada coisa. Definido em 30/12/2026, a pedido de Paulo, e jogável no protótipo 12.

- **Parte 21:** Objetivo e história.
- **Parte 22:** Modos de jogo.
- **Parte 23:** Avanço do jogador.
- **Parte 24:** Lobby e telas.

As regras da batalha estão no arquivo 1. Os textos completos e as frotas de cada lição e missão estão em `claude/campanha_e_academia.json`.

---

## Parte 21: Objetivo e história

### Objetivo do jogador

**Reacender os 9 Faróis e provar na Arena que é o melhor comandante.**

| Prazo | O que o jogador persegue |
| --- | --- |
| Nesta luta | Destruir a frota rival e depois a nave-mãe |
| Hoje | Vencer a próxima missão e as 10 lutas com prêmio da Arena |
| Nas próximas semanas | Acender os 9 Faróis, um por nível de jogador |
| Depois | Completar as peças, as 54 estrelas e subir na classificação do mês |

### História

Nove Faróis mantinham abertas as rotas do espaço. Numa só noite, todos se apagaram.

Quem tentou reacendê-los encontrou o **Eco**: uma frota sem tripulação, que aprende com cada batalha que vence. O jogador comanda uma nave-mãe tão antiga que o Eco não a conhece. Por isso, é a melhor chance das rotas.

- **O inimigo** captura naves das três facções, Ferro, Solar e Névoa. Isso explica por que ele usa as mesmas peças do jogador.
- **A Arena** é onde os comandantes treinam entre si.
- **O final:** o Eco copia a frota do próprio jogador. Para vencer, é preciso conhecer os próprios pontos fracos.

### Capítulos

| Capítulo | Rank | Tema visual | Faróis | Missões |
| --- | --- | --- | --- | --- |
| 1. O Cinturão | Bronze | Cinturão | Partida, Cinzas, Estaleiro | 1 a 6 |
| 2. As Ruínas | Prata | Ruínas | Bruma, Forja, Aurora | 7 a 12 |
| 3. A Nebulosa | Ouro | Nebulosa | Enxame, Muralha, Origem | 13 a 18 |

### Tom dos textos

- Frases curtas, sem termo técnico e sem piada interna.
- Cada missão tem duas falas: uma da história e uma dica de estratégia.
- Nada de violência com pessoas: as naves do Eco não têm tripulação.

---

## Parte 22: Modos de jogo

| Modo | Para quê | Vê o inimigo antes? | Prêmio |
| --- | --- | --- | --- |
| Academia | Aprender | Sim | Só na primeira vez |
| Campanha | Seguir a história e resolver desafios | Sim | Só na primeira vitória |
| Arena | Disputar com outros comandantes | Não | Até 10 lutas por dia |
| Contra o computador | Praticar | Não | Nenhum |
| Campo de provas | Comparar duas formações próprias | Sim | Nenhum |
| Desafio por código | Lutar contra um amigo | Não | Nenhum |
| Classificação do mês | Competir no nível 9, dentro da Arena | Não | Emblema |

**Campanha e Arena pedem habilidades diferentes.** Na campanha, o inimigo está à vista, e o desafio é achar a resposta. Na Arena, a formação é secreta, e vence quem monta a frota mais completa.

### Academia

Seis lutas curtas, uma ideia em cada. O jogador escolhe uma entre três respostas, e a batalha mostra o resultado. Só uma vence, conferido no motor.

| Lição | Pergunta | Resposta |
| --- | --- | --- |
| 1. Como vencer | Luta guiada, com três avisos | |
| 2. A arma certa | O rival tem dois Artilheiros | Bomba |
| 3. O escudo certo | O rival só usa bombas | Antibomba |
| 4. A posição | A nave-mãe tem Oficina e Reator | Juntas, com o Cruzador na frente |
| 5. O módulo certo | O rival ataca só com laser | Superdefletor |
| 6. O defletor | Qual nave proteger | O Artilheiro Névoa |

- **Prêmio:** 10 de experiência e 10 moedas por lição, na primeira vez.
- **Errar não custa nada.** O jogo mostra a luta e deixa tentar outra resposta.
- **A primeira lição** abre a Arena e o treino.

### Campanha

São 18 missões, 2 por Farol. A segunda é contra o guardião e acende o Farol.

- **Cada Farol abre no nível de jogador de mesmo número.**
- **Cada missão usa a formação do rank dela.** Quem está no Ouro volta ao Cinturão com a frota do Bronze.
- **Sem limite de tentativas** e sem espera.
- **Estrelas:** 1 por vencer, 2 se perder no máximo uma nave, 3 se não perder nenhuma. Conta quem está vivo no fim. Estrela não dá prêmio.

| Missões | Experiência | Moedas |
| --- | --- | --- |
| 1 a 6 | 10 | 20 |
| 7 a 12 | 20 | 30 |
| 13 a 18 | 30 | 50 |

#### Dificuldade medida

Vitórias de uma frota sorteada, sem planejar, em 150 lutas por missão. Quem monta a frota vendo o inimigo vence bem mais.

| Missão | Frota inimiga | Vitórias sem planejar |
| --- | --- | --- |
| 1. Sinal perdido | 2 Interceptadores com laser | 61% |
| 2. O primeiro guardião | Cruzador com defletor e Artilheiro | 42% |
| 3. Chuva de cinzas | 2 Artilheiros, só bombas | 60% |
| 4. Casco duplo | 2 naves com defletor | 42% |
| 5. O estaleiro acordou | Hangar | 57% |
| 6. O fim do Cinturão | Superdefletor, frota junta | 40% |
| 7. Dentro da bruma | 3 naves Névoa | 61% |
| 8. Fogo distante | 3 Artilheiros | 42% |
| 9. Ferro contra ferro | 3 naves Ferro | 57% |
| 10. A nave-mãe armada | Nave-mãe com 5 armas | 41% |
| 11. Luz que queima | 3 naves Solar e Hangar | 53% |
| 12. O guardião da Aurora | 2 Superdefletores e 1 Gerador | 38% |
| 13. O enxame | 3 Interceptadores e mais 2 | 57% |
| 14. Cinco escudos de luz | 5 defletores | 40% |
| 15. A muralha | 3 Cruzadores | 59% |
| 16. Artilharia da Muralha | 3 Artilheiros em fortaleza | 39% |
| 17. O Farol da Origem | Frota completa, com Hangar | 45% |
| 18. O Eco | Cópia da frota do jogador | Depende do jogador |

- **Só com as peças iniciais,** uma frota sorteada vence de 21% a 68% das lutas nas seis primeiras. Nenhuma missão obriga a comprar peça para passar.
- **Missão 18:** em 60 frotas testadas, 98% tinham solução movendo uma única nave.

### Arena

Regras na parte 04. O rival é outro jogador, com a formação secreta até o fim da luta. Times do computador completam e aparecem identificados.

### Contra o computador

- **Fácil, Parecido ou Difícil.** Muda a força do time e o nível das peças: 0,3 abaixo, igual ou 0,3 acima.
- **Formação secreta,** como na Arena, para servir de treino de verdade.
- **Sem limite e sem prêmio.** Se desse experiência, repetir contra o fácil seria o melhor caminho.

### Campo de provas

- **Duas formações do jogador,** do mesmo rank, uma contra a outra.
- **O resultado mostra também** o que acontece com os lados trocados.
- **Atalhos:** copiar a formação ativa e editar a outra.
- **No nível 9,** dá para ligar a condição do mês.

### Desafio por código

O jogador manda um código, e o amigo enfrenta a frota dele. Os dois usam a formação ativa do rank mais baixo entre eles. No protótipo, o código leva a frota inteira. No jogo final, tem 8 letras e números.

### O que fica para depois do lançamento

- Novos capítulos, com o Eco em outras rotas.
- PvP ao vivo e melhor de 3, se houver engajamento.
- Alianças e chat, que exigem moderação.

---

## Parte 23: Avanço do jogador

### De onde vem a experiência

| Fonte | Total | Observação |
| --- | --- | --- |
| Academia | 60 | Leva ao nível 2 |
| Campanha | 360 | Somadas as 18 missões |
| Arena | 20 por vitória, 10 por derrota ou empate | Até 10 lutas por dia |

O nível 9 pede 1.400. Com metade de vitórias, a Arena dá cerca de 150 por dia.

### Ritmo esperado

- **Primeiro dia:** Academia, Farol da Partida e as primeiras lutas da Arena.
- **Nível 9:** cerca de 7 dias.
- **Todas as peças no nível 3:** cerca de 30 dias.

São contas com metade de vitórias, sem teste com pessoas.

### O que cada nível abre

| Nível | Rank | Naves | Encaixes | Farol |
| --- | --- | --- | --- | --- |
| 1 | Bronze | 2 | 3 | da Partida |
| 2 | Bronze | 2 | 4 | das Cinzas |
| 3 | Bronze | 2 | 5 | do Estaleiro |
| 4 | Prata | 3 | 6 | da Bruma |
| 5 | Prata | 3 | 7 | da Forja |
| 6 | Prata | 3 | 8 | da Aurora |
| 7 | Ouro | 5 | 9 | do Enxame |
| 8 | Ouro | 5 | 10 | da Muralha |
| 9 | Ouro | 5 | 11 | da Origem, e a classificação do mês |

### Próximo passo

A Base sempre mostra **um único** próximo passo, nesta ordem:

1. Lições 1 a 3 da Academia.
2. Missões 1 e 2, para acender o primeiro Farol.
3. O resto da Academia.
4. A próxima missão que o nível permite.
5. A Arena, se faltar nível para a próxima missão.
6. O treino, se as 10 lutas do dia acabaram.

---

## Parte 24: Lobby e telas

### Primeira abertura

1. A história, em três frases, e o nome de comandante.
2. Direto para a lição 1. O jogador luta em menos de 1 minuto.

### Barra de navegação

Cinco abas, sempre visíveis, menos durante a luta: **Base, Frota, Campanha, Treinar e Perfil.**

### Base, o lobby

De cima para baixo:

1. **Topo:** nome, rank, nível, barra de experiência e moedas. Aparece em todas as telas.
2. **Próximo passo:** uma frase e um botão.
3. **A frota do jogador em 3D,** como está montada.
4. **Relatório de defesa,** só quando houve ataques.
5. **Os 9 Faróis:** quais estão acesos e quanto falta para o próximo nível.
6. **Arena:** o próximo rival, por que ele foi escolhido, quantas lutas com prêmio restam e "Desafiar".

### Outras telas

| Tela | O que tem |
| --- | --- |
| Frota | 3 formações por rank, cubo, peças, defletores, módulos e evolução |
| Campanha | Capítulos, Faróis, missões e estrelas |
| Missão | História, dica, frota inimiga, "Lutar" e "Preparar a frota" |
| Treinar | Academia, campo de provas, computador e desafio por código |
| Perfil | Nome, classificação, últimas lutas com replay e temas |
| Luta | 3D, vida das naves-mãe, tempo, velocidade, pausar e pular |
| Resultado | Frase do momento decisivo, prêmio, frota rival, números e próximo passo |

### Regras de interface

- **Um botão principal por bloco,** na cor de destaque.
- **O que está fechado diz como abrir.** Exemplo: "Abre no nível 4".
- **Nada pisca pedindo atenção,** e não há aviso de compra na Base.
- **Tema com preço** só aparece no Perfil, junto com o compromisso: "Dinheiro real nunca compra vantagem. Aqui só se vende aparência."
