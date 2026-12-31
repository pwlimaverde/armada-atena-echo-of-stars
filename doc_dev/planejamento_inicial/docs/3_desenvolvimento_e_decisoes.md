# Desenvolvimento e decisões

- **Parte 08:** Tecnologia.
- **Parte 09:** Equilíbrio medido.
- **Parte 10:** Decisões.
- **Parte 11:** Roteiro.

Este arquivo traz só o que vale hoje.

## Parte 08: Tecnologia

### Arquivos do projeto

| Arquivo | O que é |
| --- | --- |
| 1_jogo_e_regras.md | Visão, combate, peças, níveis, Arena e moedas |
| 2_negocio_e_mercado.md | Receita, mercado, leis e lojas |
| 3_desenvolvimento_e_decisoes.md | Tecnologia, medições, decisões e roteiro |
| claude/4_especificacao_tecnica.md | Como construir: requisitos, motor, API, telas, segurança e tarefas |
| claude/5_historia_modos_e_lobby.md | Objetivo, história, modos, avanço e lobby |
| motor_de_batalha.js | Regras oficiais da batalha. O cabeçalho explica códigos e constantes |
| simulador_de_equilibrio.js | Sorteia times, faz batalhas e mede o equilíbrio |
| claude/gerar_casos_de_teste.js | Gera as batalhas que provam que o motor em Rust repete o JavaScript |
| claude/campanha_e_academia.json | Textos, frotas e prêmios das 6 lições e 18 missões |
| claude/banco_de_dados.sql | Tabelas do servidor, executadas em PostgreSQL 16 |
| claude/prototipo_12.html | O jogo atual, em uma página |

Para medir o equilíbrio, com o motor e o simulador na mesma pasta:

```
node simulador_de_equilibrio.js 300
```

Com 300 batalhas por nível, leva cerca de 30 segundos. Com 2.000, cerca de 3 minutos e meio. A mesma quantidade repete sempre os mesmos números.

### Como o motor funciona

- **Sem sorteio:** as mesmas duas formações, na mesma ordem, dão sempre o mesmo resultado. Isso permite refazer a batalha no servidor.
- **Decisões simultâneas:** em cada passo, todos decidem com o mesmo mapa, e os avanços saem juntos no fim.
- **Replay leve:** basta guardar as duas formações, a versão do motor e a condição do mês.
- **Passo de 0,1 segundo,** até 600 passos.
- **Lista de eventos:** a interface só desenha o que o motor devolve.

### Protótipo 12

- **Tem:** Base, Frota com 3 formações por rank, campanha de 18 missões, Academia, Arena, treino, campo de provas, desafio por código, classificação com condição do mês, relatório de defesa, últimas lutas com replay e 3 temas.
- **Motor:** é uma cópia de `motor_de_batalha.js`, entre duas marcas no código. Deu eventos idênticos em 5.130 batalhas. Mudou o motor, copie de novo.
- **Rivais da Arena e do treino:** 60 times do computador por nível, cada um com pontuação medida em simulação.
- **Precisa de internet** para carregar o 3D. Sem ele, usa um mapa 2D.

**Limites:**

- Todos os rivais são do computador, menos no desafio por código.
- Os ataques do relatório de defesa são simulados.
- O progresso fica só no navegador do aparelho e começou do zero em relação ao protótipo 11.
- Não há conta, servidor, compra nem som.
- No fim do Perfil, há atalhos de teste para mudar nível, moedas e missões.
- Foi testado em tela de computador e de celular simulada. Falta um celular real.

### Arquitetura

| Parte | Escolha | Motivo |
| --- | --- | --- |
| Servidor | Um só, em Rust, numa VPS | Escolha de Paulo |
| Jogo no PC e no Android | Godot 4, com um projeto só | Gratuito, sem taxa sobre a receita, com editor 3D e exportação para Windows e Android |
| Banco de dados | PostgreSQL | Paulo já trabalha com SQL |
| Conversa entre os dois | API HTTP com JSON | Não há disputa ao vivo |
| Cálculo da batalha | Só no servidor | Um motor só e nenhum resultado falso |

- **Batalha:** o jogo pede a luta, o servidor calcula tudo e devolve a lista de eventos. O jogo só desenha.
- **Internet:** é obrigatória para lutar. Montar a frota funciona sem conexão.
- **Hospedagem:** no computador de Paulo durante o desenvolvimento, e numa VPS gratuita a partir da fase 6. VPS paga só com receita.
- **Ordem:** motor, servidor, jogo. O motor em Rust só é aceito se repetir o JavaScript.

### Cuidados

- **Nunca enviar a formação do rival da Arena antes da luta.** Se ela chegar ao aparelho, alguém consegue ler.
- **Validar a montagem no servidor.** O motor não confere os limites.
- **Guardar a versão do motor e a condição** em cada batalha.
- **Nunca confiar** em moedas, experiência ou níveis enviados pelo aparelho.

---

## Parte 09: Equilíbrio medido

Resultados com as regras atuais. Depois de qualquer mudança de número, rode `simulador_de_equilibrio.js` e atualize esta parte.

Medido em 30/12/2026 com `node simulador_de_equilibrio.js 2000`, em times sorteados com peças de nível 1.

### Resultado geral

| Nível | Rank | Naves | Encaixes | Duração média | Nave-mãe destruída | Lado A vence | Vitória por nave |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Bronze | 2 | 3 | 27 s | 98% | 49% | 47% a 54% |
| 2 | Bronze | 2 | 4 | 27 s | 98% | 50% | 47% a 54% |
| 3 | Bronze | 2 | 5 | 27 s | 99% | 48% | 47% a 53% |
| 4 | Prata | 3 | 6 | 27 s | 99% | 49% | 48% a 51% |
| 5 | Prata | 3 | 7 | 27 s | 99% | 47% | 49% a 52% |
| 6 | Prata | 3 | 8 | 27 s | 100% | 50% | 48% a 51% |
| 7 | Ouro | 5 | 9 | 28 s | 100% | 49% | 48% a 52% |
| 8 | Ouro | 5 | 10 | 28 s | 100% | 49% | 48% a 52% |
| 9 | Ouro | 5 | 11 | 28 s | 100% | 50% | 49% a 51% |

- **Todas as naves estão dentro da meta.**
- **Pulso da nave-mãe:** causa de 4% (Ouro) a 5% (Bronze) do dano sofrido pelas naves.
- **Trocar quem ataca** muda o vencedor em 1% a 2% das lutas.

### Trecho final e virada

| Medida | Bronze | Prata | Ouro |
| --- | --- | --- | --- |
| Vence quem perdeu a primeira nave | 19% a 22% | 27% a 28% | 31% a 32% |
| Duração depois que um lado perde a frota | 7 a 8 s | 6 s | 5 s |
| Vence quem ficou sem frota | 5% | 3% a 4% | 2% |

### Informação sobre o rival

Um jogador atento escolhe a melhor entre 12 formações, conforme o que pode ver do rival. Foram 130 lutas por medida, com margem de até 9 pontos.

| O que ele vê antes da luta | Vitórias |
| --- | --- |
| Toda a formação, como na campanha | 94% a 98% |
| Nada da formação, como na Arena | 64% a 72% |
| Não planeja, usa uma formação qualquer | 41% a 54% |

### Rival de força parecida

Pontuação oculta que começa em 1.000 e muda 25 por luta, contra 70 rivais do mesmo nível. É uma amostra pequena, com 3 jogadores em cada um dos níveis 2, 5 e 8.

| Formação do jogador | 20 primeiras lutas | 40 seguintes |
| --- | --- | --- |
| Entre as melhores | 65% a 75% | 63% a 70% |
| Média | 50% a 65% | 48% a 50% |
| Entre as piores | 30% a 40% | 25% a 40% |

### Arma contra classe

Vitórias com todas as naves usando a arma que melhor ou pior encaixa no rival, em 1.000 batalhas por medida:

| Nível do jogador | Melhor arma | Pior arma |
| --- | --- | --- |
| 2 | 67% | 36% |
| 5 | 61% | 43% |
| 8 | 66% | 45% |

### Hangar e facções

- **Hangar:** times com ele vencem de 53% a 58% dos times sem ele, em 1.500 batalhas por medida. Outros módulos ficam entre 47% e 55%. A nave que volta dura de 5 a 7 segundos.
- **Três naves da mesma facção:** vencem de 59% a 61% na Prata e de 52% a 53% no Ouro.

As medidas de informação, arma contra classe e facções foram feitas antes do último ajuste na volta pelo Hangar.

### Quanto pesa o nível das peças

| Confronto | Nível 1 do jogador | Nível 4 | Nível 7 |
| --- | --- | --- | --- |
| Peças de nível 2 contra 1 | 72% | 77% | 83% |
| Peças de nível 3 contra 2 | 69% | 76% | 79% |
| Peças de nível 3 contra 1 | 87% | 94% | 96% |

Vitórias do time com peças melhores, conforme a diferença de nível médio, em 4.000 batalhas nos níveis de jogador 2, 5 e 8:

| Diferença média | Vitórias |
| --- | --- |
| Até 0,25 | 52% a 55% |
| De 0,25 a 0,5 | 57% a 64% |
| De 0,5 a 1 | 67% a 74% |
| Mais de 1 | 78% a 88% |

É por isso que o rival da Arena fica a até 0,25.

### Quanto pesa o nível do jogador

- **Dentro do mesmo rank:** o nível seguinte vence de 60% a 68%.
- **Ao mudar de rank:** vence praticamente 100%, por ter mais naves.

Por isso, os rivais são sempre do mesmo nível de jogador.

### Ritmo das moedas

Com metade de vitórias na Arena, a Academia feita e as missões vencidas assim que abrem, o jogador acumula cerca de 340 moedas até a Prata, 1.080 até o Ouro e 2.000 até o nível 9. Liberar os 12 modelos que faltam custa 360.

### Estilos de frota

Vitórias de cada estilo contra os outros três, com o mesmo número de encaixes:

| Estilo | Nível 1 | Nível 4 | Nível 7 | Nível 9 |
| --- | --- | --- | --- | --- |
| Canhão: armas na nave-mãe | 51% | 37% | 24% | 39% |
| Fortaleza: superdefletor e apoio, frota junta | 54% | 51% | 65% | 63% |
| Escolta: defletores e apoio, frota junta | 48% | 57% | 51% | 48% |
| Mista | 46% | 52% | 58% | 48% |

**Ponto fraco conhecido:** no Ouro, a Fortaleza é forte e o Canhão, fraco. A revisão será com dados de jogadores reais.

### Condições do mês

No nível 9, com 2.000 batalhas por medida, em peças de nível 1 e de nível 3:

| Condição | Vitória por nave | Duração | Lado A vence | Trocar o lado muda |
| --- | --- | --- | --- | --- |
| Nenhuma | 48% a 53% | 28 a 29 s | 50% a 51% | 2% |
| Tempestade iônica | 48% a 52% | 26 s | 51% | 1% a 2% |
| Vazio profundo | 48% a 53% | 28 a 29 s | 50% a 52% | 1% a 2% |
| Radiação | 48% a 53% | 29 a 30 s | 50% a 51% | 1% a 2% |

Nos níveis 2, 5 e 8, cada condição mudou o vencedor em 7% a 20% das lutas, e das 10 melhores formações só de 5 a 8 seguiram no topo. É o que obriga a repensar a frota.

### Academia e campanha

- **Academia:** nas lições 2 a 6, só a resposta certa vence. Conferido no motor.
- **Campanha:** a dificuldade de cada missão está na parte 22.

### Metas para uma mudança ser aceita

- Cada nave entre 45% e 55% de vitórias em times aleatórios de mesmo nível.
- Duração média entre 25 e 50 segundos.
- Pelo menos 70% das batalhas decididas pela destruição da nave-mãe.
- Os dois lados vencem entre 47% e 53%.
- Trocar o lado muda o vencedor em menos de 5% das lutas.
- Nas lições, só a resposta certa vence. Nas missões, uma frota sem planejar vence de 35% a 65%.

### O que ainda não foi testado

- **Jogadores reais.** Todos os números vêm de batalhas entre times gerados por computador, e só pessoas dizem se é divertido.
- **O ritmo real de progresso.** As contas supõem metade de vitórias.

---

## Parte 10: Decisões

Só Paulo aprova. Ao mudar algo, atualize a lista e acrescente uma linha no Histórico.

### Decidido

**Nome**
- O jogo se chama Armada Atena: Eco das Estrelas. Em inglês, Armada Atena: Echo of Stars. "Atena" se escreve sem H em todos os idiomas.

**Negócio**
- Orçamento zero, com Paulo e agentes do Claude.
- Sem vantagem paga, sem anúncio e sem sorteio pago, com compromisso público.
- Renda com temas visuais e pacote apoiador.
- Jogo grátis na Steam e no Google Play, com cada taxa de loja paga só ao chegar à fase dela.
- Três temas no lançamento, todos do espaço: Nebulosa grátis, Cinturão e Ruínas pagos.

**Tecnologia**
- Servidor único em Rust, que calcula as batalhas, com PostgreSQL.
- Jogo em Godot 4, com um projeto só para PC e Android.
- Lutar exige internet.

**Objetivo e modos**
- Objetivo: reacender os 9 Faróis e provar na Arena que é o melhor comandante.
- Academia com 6 lições e campanha com 18 missões, que dão experiência e moedas na primeira vez.
- Arena contra outros jogadores, com até 10 lutas com prêmio por dia.
- Treino contra o computador, campo de provas e desafio por código, sem prêmio.
- Lobby com um único próximo passo e cinco abas: Base, Frota, Campanha, Treinar e Perfil.
- PvP ao vivo só no futuro.

**Mapa e batalha**
- Montagem em cubo 3x3x3 e voo em 5 colunas por 5 alturas e 7 linhas, em 3D.
- Batalha automática de até 1 minuto, sem sorteio.
- Vence quem destruir a nave-mãe rival. Se o tempo acabar, quem causou mais dano.
- Todos atacam primeiro as naves. A nave-mãe é invulnerável até perder a última e, exposta, sofre o dobro do dano.
- Naves andam em padrões fixos. O alcance é da nave, não da arma.
- Cada arma causa 20% a mais em uma classe e 20% a menos em outra.

**Rival da Arena**
- Formação secreta até o fim da luta.
- Mesmo nível de jogador, peças de nível médio a até 0,25 e força parecida. A tela explica a escolha.
- O mesmo jogador não volta por 3 dias, ou por 7 com 100 ou mais ativos no nível.
- Times do computador completam, sempre identificados, e podem se repetir.
- Quem perde na defesa não perde nada.

**Peças e evolução**
- 9 naves, 1 de cada modelo por formação. 2 naves no Bronze, 3 na Prata e 5 no Ouro.
- Nave-mãe que anda, atira, recebe módulos e evolui com o rank.
- 8 módulos, até 2 de cada tipo, menos o Hangar. O segundo vale metade.
- Defletor acoplado na nave. Escudos Antilaser, Antimíssil e Antibomba.
- Bônus de facção: 5% com 2 naves e 8% com 3.
- 9 níveis de jogador, com 1 encaixe novo em cada, de 3 a 11.
- Peças de nível 1 a 3, com um atributo inteiro por nível. Trocar atributo é grátis.
- Até 3 formações salvas por rank, com uma ativa.
- Depois do nível 9, classificação mensal, com uma condição do espaço por mês e prêmio só de aparência.

### Definido no desenvolvimento

Paulo pediu estas definições. Os valores são iniciais e podem mudar depois do teste com pessoas:

- História do Eco, nomes dos Faróis, das missões e dos capítulos.
- Prêmios da Academia e da campanha, e regra das estrelas.
- Ordem do próximo passo na Base.
- Força dos três níveis de treino.
- Pontuação oculta: começa em 1.000 a cada nível e muda 25 por luta. No nível 9, muda até 32.
- Prazo sem repetir rival: 3 dias, 7 dias e o limite de 100 jogadores ativos em 30 dias.
- Desafio por código com a formação do rank mais baixo entre os dois.
- Ordem das condições do mês: Tempestade iônica, Vazio profundo e Radiação.

### Em aberto

Nada impede o desenvolvimento.

| Assunto | Quando | O que falta |
| --- | --- | --- |
| Confirmar o nome, em português e em inglês | Antes de criar a identidade visual | Pesquisa no INPI e nas lojas |
| Ajuste de estilos, naves e ritmo | Depois do teste com pessoas | Dados de jogadores reais |
| MEI, contrato e leis | Fase 8 | Contador e advogado |

### Ideias já testadas e recusadas

Para não voltar a elas sem um motivo novo:

- **Ver a formação do rival na Arena:** quem planejava vencia de 94% a 98%.
- **Repetir o rival até vencer, ou melhor de 3 assíncrono:** vira tentativa e erro.
- **Tiro crítico ou outro sorteio:** mudava o vencedor em 9% a 26% das vezes, sem erro do jogador.
- **Prêmio no treino contra o computador:** repetir contra o fácil seria o melhor caminho.
- **Bônus de facção de 10% e 15%:** quase obrigava a juntar as três naves na Prata.
- **Chamariz, Camuflagem, Propulsor, Interferidor e Poço gravitacional:** valiam quase o mesmo que um encaixe vazio.
- **Módulo Mina e ordens por nave:** reforçavam a defesa, que já é forte.
- **Hangar com volta na hora, no mesmo lugar:** a nave caía de novo em cerca de 2 segundos.
- **Pontos de atributo soltos:** até 15 toques por nave, sem ganho de estratégia.
- **Condições Campo de detritos, Nebulosa densa e Gravidade alta:** mudavam pouco ou quebravam o equilíbrio.

### Tecnologias avaliadas e recusadas na versão 1

Avaliadas em 30/12/2026 por análise, sem teste prático:

| Recusada | Motivo | Quando rever |
| --- | --- | --- |
| Motor em Rust dentro do Godot (GDExtension) | O suporte a Android do [godot-rust](https://github.com/godot-rust/gdext) é experimental, e o jogo só desenha a luta calculada no servidor | Se lutar sem internet virar requisito |
| gRPC ou WebSockets | A luta é um pedido e uma resposta | PvP ao vivo |
| Redis | O PostgreSQL atende ranking, sessões e escolha de rival nesse tamanho | Lentidão medida no banco |
| API separada em Python (FastAPI) | Segundo serviço para uma pessoa manter. As métricas saem do banco com SQL | Necessidade de um painel próprio |
| Pacote Claude Code Game Studios | São cerca de 49 agentes e 73 skills, demais para o plano Pro. O CLAUDE.md e as tarefas da parte 19 já organizam o trabalho | Se faltar um agente específico |

### Histórico

| Data | O que mudou |
| --- | --- |
| 30/12/2026 | Regras da batalha, peças, níveis e moedas aprovadas por Paulo |
| 30/12/2026 | Pesquisa de jogos parecidos, 6 propostas aprovadas, especificação técnica e banco de dados |
| 30/12/2026 | Paulo apontou que faltavam lobby, avanço, tutorial, história, modos e um objetivo claro. Entram a campanha, a Academia, a Base e o protótipo 12, com o campo de provas. A documentação passa a ter só o que vale |
| 30/12/2026 | Paulo escolheu o nome Armada Atena: Eco das Estrelas, no lugar de Frota hexagonal. Em inglês, Armada Atena: Echo of Stars. Falta pesquisar no INPI e nas lojas |
| 30/12/2026 | Stack mantida depois de comparada com um documento externo. Paulo aprovou registrar as tecnologias recusadas na versão 1 |

---

## Parte 11: Roteiro

A ordem reduz o risco: primeiro provar que diverte, depois construir. Cada fase termina com algo que se pode usar.

| Fase | Objetivo | Termina quando |
| --- | --- | --- |
| 1. Protótipo 12 (pronto) | Jogo completo em uma página, sem servidor | O motor do protótipo dá o mesmo resultado do arquivo |
| 2. Validar a diversão | Testar o protótipo com 5 a 10 pessoas | Está claro o que manter, simplificar e cortar |
| 3. Motor em Rust | Reescrever o motor e comparar com o JavaScript | Os dois dão o mesmo resultado em 5.000 batalhas |
| 4. Servidor | API, contas, formações, Academia, campanha e Arena contra o computador | Dá para jogar tudo isso pela API |
| 5. Jogo em Godot | Base, montagem, campanha e batalha 3D no PC e no Android | Dá para instalar e jogar nos dois com a mesma conta |
| 6. Ranking real | Times de outros jogadores e classificação | Duas pessoas se desafiam em aparelhos diferentes |
| 7. Teste fechado | 12 pessoas por 14 dias, exigência do Google | O Google libera a publicação |
| 8. Lançamento | Nome, lojas, temas pagos e divulgação | O jogo está público |

As tarefas das fases 3 a 8 estão na parte 19, no arquivo 4.

**As fases 2 e 3 podem andar juntas,** porque os números ficam em um arquivo separado do código do motor. Da fase 4 em diante, espere o resultado do teste com pessoas.

### O que fazer agora

- [ ] Paulo joga do início, em um celular real, e anota o que confunde.
- [ ] Definir de 5 a 10 pessoas para o teste, com e sem costume de jogar.
- [ ] Observar sem explicar nada. O jogo precisa ensinar sozinho.
- [ ] Fazer as mesmas perguntas a todos.

Perguntas para o teste:

1. Qual é o seu objetivo neste jogo?
2. O que você precisa fazer para vencer uma batalha?
3. Por que você ganhou ou perdeu a última?
4. As lições ajudaram, ou foram longas demais?
5. O que foi mais chato na montagem?
6. Deu para acompanhar a batalha em 3D e entender os três setores?
7. Você preferiu a campanha ou a Arena? Por quê?
8. Você jogaria de novo amanhã?

### Conversas sugeridas

- **Ajustes:** "Joguei o protótipo 12 e anotei estes pontos. O que vale mudar?"
- **Teste com pessoas:** "Monte um roteiro de teste do protótipo 12."
- **Motor:** "Faça as tarefas M1 e M2 da parte 19."
- **Nome:** "Pesquise Armada Atena no INPI, na Steam e no Google Play."
