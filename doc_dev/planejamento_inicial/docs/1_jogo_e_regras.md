# Jogo e regras

- **Parte 01:** Visão do jogo.
- **Parte 02:** Combate e mapa.
- **Parte 03:** Naves, nave-mãe e módulos.
- **Parte 04:** Nível do jogador, Arena e moedas.

História, modos e lobby estão em `claude/5_historia_modos_e_lobby.md`.

## Parte 01: Visão do jogo

Armada Atena: Eco das Estrelas é um jogo de estratégia espacial em que o jogador monta uma frota em volta da nave-mãe e luta em batalhas automáticas de até 1 minuto. Vence quem destruir a nave-mãe rival. O nome foi escolhido em 30/12/2026 e ainda precisa ser pesquisado no INPI e nas lojas.

**Objetivo do jogador:** reacender os 9 Faróis na campanha e provar na Arena que é o melhor comandante.

### Por que este jogo existe

Paulo jogou Galaxy Legend e se frustrou com duas coisas:

- **Quem pagava evoluía muito mais rápido** e deixava os outros para trás.
- **Informação e dificuldade demais** para algo que deveria divertir.

A resposta é um jogo em que a evolução vem de jogar, como em League of Legends, e em que as regras são poucas, mas geram muitas combinações.

### Princípios

1. **Dinheiro real nunca compra vantagem:** nem poder, nem velocidade, nem moeda do jogo.
2. **Sem anúncios e sem sorteio pago.**
3. **Vence a melhor estratégia:** posição, combinação e escolha de armas e escudos.
4. **Simples de usar:** cada regra nova precisa caber em uma frase.
5. **Tudo tem tema de espaço.**
6. **Nada que exija gasto fixo** antes de o jogo gerar receita.

Além disso, o jogo precisa ser expansível: novas naves, temas e níveis entram sem mudar a base.

### O ciclo do jogador

1. **Montar** a frota no cubo e equipar a nave-mãe. Meta de até 2 minutos.
2. **Lutar:** a próxima missão da campanha, com o inimigo à vista, ou um rival surpresa na Arena.
3. **Assistir** à batalha automática. Até 1 minuto.
4. **Entender** por que ganhou ou perdeu.
5. **Ajustar** a frota ou gastar as moedas para evoluir, e seguir para a próxima luta.

### Referências

| Jogo | O que aproveitamos | O que evitamos |
| --- | --- | --- |
| Galaxy Legend | Arena em que se desafia rivais para subir | Vantagem paga e VIP que tranca funções |
| Starborne: Frontiers | Posição na formação e facções | Sorteio de naves e excesso de sistemas |
| Teamfight Tactics | Posicionamento e batalha automática | Partida longa e excesso de informação |
| Super Auto Pets | Disputa contra times salvos de outros jogadores | |
| Pokémon | Preparar o time antes de disputar | |

### Limites do projeto

- **Equipe:** Paulo e agentes do Claude.
- **Orçamento:** zero. Só a renda do próprio jogo é reinvestida.
- **Ferramentas:** plano Pro do Claude. O Max entra quando houver receita recorrente.

### Fora da primeira versão

- PvP ao vivo e melhor de 3. Entram no futuro, se houver engajamento.
- Alianças, chat e guerras entre grupos.
- Peças acima do nível 3 e ranks acima do Ouro.

---

## Parte 02: Combate e mapa

Como o mapa funciona, como a batalha acontece e como o dano é calculado. Os valores de cada peça estão na parte 03, e os limites por nível do jogador, na parte 04.

### Montagem

O jogador monta a frota em um cubo 3x3x3, com 27 quadrantes.

- **Três setores empilhados:** Superior, Central e Inferior, cada um com 3 colunas e 3 linhas.
- **Código do quadrante:** setor, coluna e linha. S2F é Superior, coluna 2, frente. Os setores são S, C e I. As linhas são F (frente), M (meio) e T (trás).
- **Nave-mãe** sempre em C2T: Setor Central, coluna 2, trás. Todos sabem de onde ela sai.
- **Naves** em qualquer um dos outros 26 quadrantes, uma por quadrante.
- **Um modelo de cada nave** por frota.
- **Módulos** se acoplam na nave-mãe e não ocupam quadrante. São até 2 de cada tipo, menos o Hangar, que é 1 só.
- **Defletor** se acopla em uma nave e também não ocupa quadrante. É 1 por nave.
- **Encaixes:** cada módulo ou defletor ocupa 1. O total vem do nível do jogador.
- **A mesma formação ataca e defende.** O jogador guarda até 3 por rank e escolhe qual é a ativa.
- **Formação secreta na Arena:** antes da luta, o jogador vê só o nome, o nível e o nível médio das peças do rival. Naves, posições, armas, escudos, defletores e módulos ficam escondidos. Depois da luta, tudo fica visível. Na campanha e na Academia, o inimigo aparece antes.

### Mapa de voo

Na batalha, os dois cubos ficam frente a frente dentro de um campo maior.

- **Tamanho:** 5 colunas, 5 alturas e 7 linhas, com 175 quadrantes. São 3 linhas de cada lado e 1 neutra no meio.
- **Corredor de voo:** cada cubo de montagem fica no miolo do seu lado. As naves podem voar no corredor de 1 quadrante em volta dele.
- **Distância:** soma das diferenças de coluna, linha e altura. Uma nave de alcance 3 acerta um alvo 2 quadrantes à frente e 1 abaixo.
- **Vizinhança:** cada quadrante tem até 6 vizinhos: frente, trás, dois lados, cima e baixo.
- **Um quadrante, uma nave.** Vale também para a nave-mãe.

### Batalha

A batalha dura até 60 segundos, sem interferência do jogador.

#### Quem vence

1. **Destruiu a nave-mãe rival:** vence na hora.
2. **O tempo acabou:** vence quem causou mais dano à nave-mãe rival.
3. **Dano às naves-mãe igual** (diferença de até 0,5%): vence quem causou mais dano às naves rivais.
4. **As duas naves-mãe caem no mesmo instante:** empate.

#### A regra central

- **Naves primeiro:** enquanto houver nave rival, todos atacam as naves, inclusive a nave-mãe.
- **Nave-mãe invulnerável:** ela não sofre dano até perder a última nave da frota.
- **Depois disso,** a nave-mãe fica exposta, vira o alvo de todos e sofre o dobro do dano.

#### O que cada peça faz

1. **Procura o alvo mais próximo ao alcance.** Em empate, escolhe o que tem menos vida.
2. **Com alvo ao alcance,** para e atira nele até destruí-lo ou ele sair do alcance.
3. **Sem alvo ao alcance,** avança pelo caminho mais curto que seu padrão permite.

Todos decidem ao mesmo tempo, com o mesmo mapa. Se dois rivais querem o mesmo quadrante, passa o de avanço mais rápido. Em empate, passa o de mais vida.

**Nada bloqueia os tiros no caminho.** Quem segura o dano é o defletor, em quem o carrega.

### Movimento

Cada nave segue um padrão fixo, como no xadrez.

| Padrão | Como anda | Ponto forte | Ponto fraco |
| --- | --- | --- | --- |
| Passo | 1 quadrante em qualquer direção | Contorna obstáculos | Lento |
| Reta | Até 2 quadrantes em linha reta | Chega rápido | Precisa de caminho livre |
| Salto | 2 quadrantes, passando por cima das peças, ou 1 para cima ou para baixo | Ignora obstáculos | Não faz ajuste curto no mesmo setor |
| Flanco | 1 quadrante, preferindo as laterais | Ataca pelos lados | Caminho mais longo |

- **Nave-mãe:** anda em Passo.
- **Sem saída:** se o padrão não alcança o alvo, a nave anda 1 quadrante em qualquer direção para contornar.
- **Primeiro avanço:** acontece na metade do intervalo normal, para a luta engrenar logo.

### Armas

A nave atira com todas as armas que escolheu, cada uma no seu ritmo. O alcance é sempre o da nave.

| Arma | Dano com 100% de força | Intervalo | Característica |
| --- | --- | --- | --- |
| Laser | 28 | 0,6 s | Rápido e constante. O defletor segura |
| Míssil | 52 | 1,3 s | O defletor segura, mas gasta o dobro da carga |
| Bomba | 52 | 1,5 s | Ignora o defletor e causa 25% do dano nos vizinhos do alvo |
| Pulso (só da nave-mãe) | 4 a 6 | 1,0 s | Só atinge naves. Nem defletor nem escudo o reduz |

#### Cada arma vence uma classe

| Arma | 20% a mais em | 20% a menos em |
| --- | --- | --- |
| Laser | Interceptadores | Cruzadores |
| Míssil | Cruzadores | Artilheiros |
| Bomba | Artilheiros | Interceptadores |

Vale para as armas das naves e as da nave-mãe. Não vale para o pulso nem para o dano na nave-mãe. Como a formação do rival é secreta, a arma pode encaixar bem ou mal na frota que aparecer.

### Proteção

- **Escudos da nave:** cada escudo reduz em 30% o dano de um tipo. O Antilaser protege contra laser, o Antimíssil contra míssil e o Antibomba contra bomba.
- **Defletor da nave:** tem uma carga que absorve laser e míssil antes de a vida cair. A carga não volta durante a luta.
- **Superdefletor da nave-mãe:** faz o mesmo para a nave-mãe e para as naves a até 2 quadrantes dela. A nave gasta primeiro o próprio defletor.

### Cálculo do dano

- **Dano do tiro da nave** = dano da arma × força da arma × ataque da nave × bônus Solar × bônus do Reator.
- **Dano do tiro da nave-mãe** = dano da arma × força do módulo × bônus do Reator.
- **Dano recebido pela nave** = dano do tiro × vantagem da arma × redução do escudo × redução Ferro × redução do Gerador. Depois, o defletor absorve o que puder.
- **Dano recebido pela nave-mãe exposta** = dano do tiro × 2 × redução do Gerador. Depois, o Superdefletor absorve o que puder.

Exemplo: o Artilheiro Solar (ataque 1,18) com bomba principal causa 52 × 1,18 = 61,4. Contra outro Artilheiro, a vantagem de 20% leva a 73,6. Se o alvo tiver Antibomba, o dano cai para 51,5.

### Sinergias

- **Frota perto da nave-mãe:** Reator, Oficina, Gerador e Superdefletor valem para a nave-mãe e para as naves a até 2 quadrantes dela, enquanto estiverem ali.
- **Hangar vale para a frota toda,** em qualquer lugar do mapa.
- **Segundo módulo igual vale metade.** Vale para armas, apoio e Superdefletor.
- **Facção:** o bônus ativa com 2 naves da mesma facção e cresce com 3, em qualquer lugar do mapa. Só as naves da facção recebem. Cada facção tem 3 modelos, então o bônus máximo exige os três.

| Facção | Com 2 naves | Com 3 naves |
| --- | --- | --- |
| Ferro | Recebe 5% menos dano | 8% menos |
| Solar | Causa 5% mais dano | 8% mais |
| Névoa | Espera 5% menos entre os tiros | 8% menos |

---

## Parte 03: Naves, nave-mãe e módulos

Todas as peças, seus atributos e a evolução por nível. Estes números são os mesmos do código em `motor_de_batalha.js`: mudou um, mude o outro.

### Naves

Toda nave escolhe entre 6 atributos: laser, míssil, bomba, antilaser, antimíssil e antibomba. Vida e ataque são iguais nos 3 níveis, e o ataque multiplica o dano das armas.

| Nave | Padrão | Avanço (quadrantes) | Intervalo do avanço | Alcance (quadrantes) | Vida | Ataque |
| --- | --- | --- | --- | --- | --- | --- |
| Interceptador Ferro | Reta | até 2 | 1,5 s | 1 | 660 | 1,24 |
| Interceptador Solar | Salto | 2 | 1,5 s | 2 | 640 | 1,16 |
| Interceptador Névoa | Flanco | 1 | 0,8 s | 2 | 560 | 1,18 |
| Cruzador Ferro | Passo | 1 | 1,6 s | 1 | 760 | 0,98 |
| Cruzador Solar | Reta | até 2 | 2,4 s | 1 | 740 | 1,03 |
| Cruzador Névoa | Flanco | 1 | 1,6 s | 2 | 800 | 0,90 |
| Artilheiro Ferro | Passo | 1 | 2,4 s | 3 | 480 | 1,11 |
| Artilheiro Solar | Reta | até 2 | 3,0 s | 3 | 450 | 1,18 |
| Artilheiro Névoa | Salto | 2 | 3,0 s | 4 | 460 | 1,03 |

#### Papel de cada nave

- **Interceptador Ferro:** maior ataque do jogo, mas só de perto.
- **Interceptador Solar:** pula obstáculos e chega cedo às naves de trás.
- **Interceptador Névoa:** o mais ágil, corre pelas laterais.
- **Cruzador Ferro:** contorna qualquer obstáculo e segura a linha de frente.
- **Cruzador Solar:** avança reto e aguenta muito dano.
- **Cruzador Névoa:** maior vida do jogo, pressiona pelo lado, com 1 quadrante a mais de alcance que os outros cruzadores.
- **Artilheiro Ferro:** atira de longe e contorna obstáculos.
- **Artilheiro Solar:** maior ataque à distância, mas com a menor vida.
- **Artilheiro Névoa:** maior alcance entre as naves. Precisa de proteção.

### Nave-mãe

Obrigatória, uma por time. Não gasta encaixe nem moeda, e **evolui sozinha quando o jogador muda de rank.**

| Rank | Nível da nave-mãe | Vida | Pulso, por segundo |
| --- | --- | --- | --- |
| Bronze | 1 | 650 | 4 |
| Prata | 2 | 700 | 5 |
| Ouro | 3 | 750 | 6 |

- **Movimento:** Passo, 1 quadrante a cada 2,5 s.
- **Alcance:** 2 quadrantes, para o pulso e para as armas acopladas.
- **Sem arma acoplada,** ela só tem o pulso, que não atinge a nave-mãe rival.

### Módulos e defletor

Cada peça desta tabela ocupa 1 encaixe em qualquer nível.

| Peça | Onde fica | Máximo | Efeito | Nível 1 | Nível 2 | Nível 3 |
| --- | --- | --- | --- | --- | --- | --- |
| Canhão laser | Nave-mãe | 2 | Força do laser da nave-mãe | 27% | 30% | 33% |
| Lança-mísseis | Nave-mãe | 2 | Força do míssil da nave-mãe | 27% | 30% | 33% |
| Lança-bombas | Nave-mãe | 2 | Força da bomba da nave-mãe | 27% | 30% | 33% |
| Superdefletor | Nave-mãe | 2 | Carga que absorve laser e míssil, a até 2 quadrantes | 380 | 420 | 460 |
| Reator | Nave-mãe | 2 | Mais dano, a até 2 quadrantes | 18% | 21% | 24% |
| Oficina | Nave-mãe | 2 | Conserto de vida por segundo, a até 2 quadrantes | 9 | 11 | 13 |
| Gerador | Nave-mãe | 2 | Menos dano sofrido, a até 2 quadrantes | 18% | 21% | 24% |
| Hangar | Nave-mãe | 1 | A primeira nave perdida volta em 3 s com parte da vida | 15% | 18% | 21% |
| Defletor | Uma nave | 1 por nave | Carga que absorve laser e míssil naquela nave | 320 | 350 | 380 |

O segundo módulo igual vale metade. Exemplo: dois Reatores de nível 1 dão 27% de dano, não 36%.

**Como o Hangar funciona:** 3 segundos depois de cair, a nave sai ao lado da nave-mãe, no quadrante livre mais próximo, sem recarregar o defletor. Vale uma vez por batalha. Enquanto ela não volta, e enquanto viver, a nave-mãe continua invulnerável. Se duas naves caem no mesmo instante, volta a primeira da formação.

### Nível das peças

Naves, módulos e defletor vão do nível 1 ao 3. Não confunda com o nível do jogador, que está na parte 04.

| Nível | Custo para subir | Naves | Módulos e defletor |
| --- | --- | --- | --- |
| 1 | 30 moedas para liberar | 1 arma, que é a principal | Valores básicos |
| 2 | 100 moedas | Mais 1 atributo, arma ou escudo | O efeito aumenta |
| 3 | 250 moedas | Mais 1 atributo, arma ou escudo | O efeito aumenta |

- **Um toque por nível:** o jogador escolhe o atributo, e ele já vem cheio.
- **Sem repetir:** cada atributo só pode ser escolhido uma vez por nave.
- **A vida da nave não muda com o nível.** O nível dá mais opções, não um casco maior.
- **O nível vale por modelo:** subir o Defletor melhora todos os defletores do jogador.
- **Trocar é grátis** e a qualquer hora fora da batalha.

#### Quanto vale cada atributo

- **Arma principal:** 100% de força. É a escolhida no nível 1.
- **Arma extra:** 15% de força.
- **Escudo:** 30% menos dano de um tipo.

Exemplo no nível 3: laser principal, míssil e bomba dão 130% de força total, com três tipos de ataque e nenhum escudo. Laser principal com Antimíssil e Antibomba dá 100% de força e dois escudos.

No motor, cada atributo cheio vale 5 pontos.

---

## Parte 04: Nível do jogador, Arena e moedas

Como o jogador desafia, sobe de nível e evolui. Tudo é ganho jogando.

### Nível do jogador

O nível do jogador abre encaixes na nave-mãe e mais naves na frota. O rank é o nome da faixa de níveis.

| Nível | Rank | Naves | Encaixes | Experiência total | Lutas na Arena até aqui |
| --- | --- | --- | --- | --- | --- |
| 1 | Bronze | 2 | 3 | 0 | 0 |
| 2 | Bronze | 2 | 4 | 40 | 0 |
| 3 | Bronze | 2 | 5 | 100 | 0 |
| 4 | Prata | 3 | 6 | 200 | 6 |
| 5 | Prata | 3 | 7 | 340 | 12 |
| 6 | Prata | 3 | 8 | 520 | 22 |
| 7 | Ouro | 5 | 9 | 750 | 34 |
| 8 | Ouro | 5 | 10 | 1.050 | 50 |
| 9 | Ouro | 5 | 11 | 1.400 | 70 |

- **Experiência na Arena:** vitória dá 20, e derrota ou empate dá 10.
- **Academia e campanha** também dão experiência, só na primeira vez. Valores na parte 23.
- **A conta acima** supõe metade de vitórias, a Academia feita e as missões vencidas assim que abrem.
- **O nível nunca cai,** e a experiência também não.
- **Defesa sem castigo:** quem perde enquanto está fora não perde nada.
- **Ao mudar de rank,** o jogador começa com a formação do rank anterior e completa o que falta.

### Arena

1. **Desafiar:** o jogador toca em um botão, e o jogo escolhe o rival. A formação dele é secreta.
2. **Assistir:** a batalha é automática, com velocidade 0,5x, 1x, 2x ou pular.
3. **Aprender:** o resultado explica a luta em uma frase, mostra o dano por arma, quanto os defletores e escudos seguraram e libera a formação do rival. Os dois lados podem rever a luta.
4. **Seguir:** ajustar a frota ou tocar em "Próximo rival".

- **Rivais sempre do mesmo nível de jogador.** É obrigatório: um time de nível 4 vence um de nível 3 em praticamente 100% das lutas, porque tem 1 nave a mais.
- **Peças de nível parecido:** o nível médio das peças do rival fica a até 0,25 do nível médio das peças do jogador. Só se amplia essa faixa quando faltam rivais.
- **Força parecida:** uma pontuação oculta começa em 1.000 a cada nível de jogador, sobe 25 na vitória e desce 25 na derrota. O jogo busca o rival de pontuação mais próxima.
- **Sem revanche:** o mesmo jogador não volta por 3 dias, ou por 7 quando houver 100 ou mais jogadores ativos no nível. Vale para vitória e derrota.
- **Quando faltam rivais,** entram times do computador, sempre identificados. Eles podem se repetir, começando pelo que apareceu há mais tempo.
- **10 lutas com prêmio por dia.** Depois disso, o treino continua livre, contra times do computador, sem experiência nem moedas.
- **PvP ao vivo:** fica para o futuro, se houver engajamento. A melhor de 3 entra nesse modo.

### Lutas sem prêmio

O treino contra o computador, o campo de provas e o desafio por código não dão moeda nem experiência, não contam no limite do dia e não mudam a pontuação. Regras na parte 22.

### Telas que ajudam o jogador

- **Por que este rival:** antes da luta, a tela mostra "Mesmo nível, peças parecidas, força próxima" ou "Time do computador".
- **Relatório de defesa:** ao voltar, o jogador vê quantos rivais sua frota enfrentou e venceu enquanto ele estava fora.
- **Resultado em uma frase:** mostra o momento decisivo. Exemplo: "Aos 12 s, seu Artilheiro Solar caiu a 4 quadrantes da nave-mãe, sem defletor".
- **Botão "Próximo rival":** na tela de resultado, para lutar de novo com a mesma frota em um toque.
- **Primeira luta guiada:** é a lição 1 da Academia, com três avisos: "Destrua as naves", "A nave-mãe ficou exposta" e "Você venceu".

### Moedas e progresso

Há uma moeda só, ganha jogando.

| Item | Moedas |
| --- | --- |
| Vitória na Arena | +30 |
| Derrota ou empate na Arena | +10 |
| Lição da Academia, na primeira vez | +10 |
| Missão da campanha, na primeira vitória | +20, +30 ou +50, conforme o capítulo |
| Liberar um modelo novo | 30 |
| Subir uma peça para o nível 2 | 100 |
| Subir uma peça para o nível 3 | 250 |

- **O jogador começa com** 40 moedas, a nave-mãe e 6 modelos: Cruzador Ferro, Interceptador Solar, Artilheiro Solar, Defletor, Reator e Canhão laser.
- **Para completar tudo:** liberar os outros 12 modelos e levar os 18 ao nível 3 custa 6.660 moedas. Descontando as 40 iniciais e as 660 da Academia e da campanha, com 10 lutas com prêmio por dia e metade de vitórias, são cerca de 30 dias.
- **Para chegar ao nível 9:** no mesmo ritmo, cerca de 7 dias. O jogador chega ao nível máximo bem antes de completar as peças.

### Depois do nível 9: classificação

A classificação dá objetivo a quem já abriu tudo. Entra junto com o ranking real, na fase 6 do roteiro.

- **Só para o nível 9.** Cada mês é uma temporada, e todos começam com 1.000 pontos.
- **Vencer** um rival de pontuação maior vale mais pontos, e **perder** para um de pontuação menor tira mais.
- **No nível 9,** a pontuação da classificação fica no lugar da pontuação oculta na escolha do rival.
- **Prêmio só de aparência:** um emblema no perfil. Nunca moeda, peça ou força.
- **Condição do mês:** cada temporada muda uma regra do espaço, igual para todos e avisada antes. Vale só no nível 9 e entra depois do ranking real.

| Condição | O que muda | Ordem |
| --- | --- | --- |
| Tempestade iônica | Defletores e Superdefletores têm metade da carga | 1º mês |
| Vazio profundo | Módulos e Superdefletor alcançam 3 quadrantes, em vez de 2 | 2º mês |
| Radiação | A Oficina conserta o dobro | 3º mês, e volta ao começo |
