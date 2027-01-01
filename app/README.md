# Cliente

O jogo para Windows e Android. A lógica fica em `rust/`; as cenas, em `godot/`. O porquê de cada divisão está em [arquitetura](../docs/arquitetura.md#cliente).

| Pasta | Conteúdo |
| --- | --- |
| `rust/crates/cliente_nucleo` | Rede gRPC, conta do aparelho, `chave` da luta e leitor de eventos. Não conhece o Godot nem o motor |
| `rust/crates/cliente_godot` | Extensão: `ClienteDoJogo` (rede, no autoload `Servidor`) e `LeitorDaLuta` (sinais de uma luta) |
| `godot/telas` | Uma cena por tela. `principal.tscn` abre o jogo, troca as telas e traz o topo e as abas; `inicio.tscn` traz a abertura ou, com conta, a Base (`base.tscn`) |
| `godot/autoload` | `Servidor` (rede), `Ajustes` (som e clarões, em `user://ajustes.cfg`) e `Sons` |
| `godot/batalha` | O campo em 3D, os cascos, os escudos e os tiros |
| `godot/temas` | `interface.tres`: letra, margens e cores dos controles. Vale no jogo inteiro. `nebulosa/`: o céu e os materiais do tema |
| `godot/sons` | Os sons, gerados por `ferramentas/gerar_sons.js`. Não edite à mão |
| `godot/textos` | `pt_BR.csv`: todo texto de tela |
| `godot/testes` | Conferência da luta pelo CI. Não entra no pacote do jogo (D5) |

## Abrir no Windows, sem compilar

Precisa do [Godot 4.7.2](https://godotengine.org/download/archive/4.7.2-stable/), a versão sem .NET. `<id>` é uma execução verde do workflow `Biblioteca do cliente no Windows`:

```sh
gh run list --workflow cliente-windows.yml --status success --limit 3
gh run download <id> -n cliente-windows -D app/godot/bin
gh run download <id> -n servidor-minimo-windows -D servidor-minimo
```

1. Abra `servidor-minimo/servidor_minimo.exe` e deixe a janela aberta.
2. No Godot, importe `app/godot/project.godot`. **Baixe a DLL antes:** sem ela, as cenas não abrem. Na primeira vez, erros sobre `pt_BR.translation` são esperados, porque ele ainda não foi gerado. Se o Godot fechar sozinho, abra de novo.
3. Rode com F5, escolha qualquer nome, crie a conta e toque em "Treinar". "Voltar" e Esc saem da luta. Ela tem 12 peças e termina em derrota, só com a nave-mãe rival viva, com 644 de vida na tela (643,44 no arquivo).

## Servidor e conta

Vale o primeiro endereço que existir:

| Onde | Para quê | Arquivo da conta |
| --- | --- | --- |
| `override.cfg`, em `app/godot` ou ao lado do executável | Teste no PC com outra máquina | `conta_de_teste.token` |
| `ARMADA_ENDERECO_DO_SERVIDOR`, ao compilar | O jogo de verdade. Só `https://` | `conta.token` |
| `http://127.0.0.1:50051` | Servidor mínimo | `conta_de_teste.token` |

```ini
[armada]
servidor/endereco="http://127.0.0.1:8480"
```

- **No celular,** não há `override.cfg` ao lado do app: o APK de teste preenche `servidor/endereco` em `project.godot` antes de exportar (D6). Não testado.
- **Certificado:** em `https://`, o app só confia na autoridade de `ARMADA_CERTIFICADO_DA_AUTORIDADE`, o PEM embutido ao compilar. Sem ela, não conecta. Nenhuma autoridade pública vale.
- **De onde vêm:** dos secrets `ENDERECO_DO_SERVIDOR` e `CERTIFICADO_DA_AUTORIDADE`. **Os artefatos dos PRs não os levam:** quem os usa é o [instalador para Windows](../docs/instalador-windows.md), que sai cifrado. Compilar sem eles não dá erro, e o jogo procura a própria máquina; no instalador, o CI confere.
- **IPv6:** se o do servidor não responde, o app tenta o IPv4 em 0,3 s, sem esperar o prazo. O CI confere.
- **Conta:** o token fica em `user://` (no Windows, `%APPDATA%/Armada Atena`). Apagar o arquivo perde a conta. Se trocar de servidor de teste, apague `conta_de_teste.token` ou crie outra conta quando o jogo pedir.
- **Treino fechado:** no servidor de verdade, a conta nova começa pela lição 1, que abre a Arena e o treino. O servidor mínimo não tem lições, e a conta vai direto para a primeira tela.

## Como cada evento aparece

| Evento | Na tela |
| --- | --- |
| Avanço | Desliza até o quadrante |
| Tiro | De luz. Laser: feixe. Míssil: esfera com rastro. Bomba: esfera que se abre. Pulso: anel |
| Dano e conserto | A barra e o número mudam. O casco pisca em branco, ou em verde no conserto |
| Defletor | Bolha azul acende, com uma onda do lado de onde veio o tiro. Sem carga, estilhaça |
| Queda | Explode, e a nave-mãe acende o anel e o nome "Hangar" até a nave voltar |
| Volta | Sai da nave-mãe com bolha roxa |
| Destruição | Explode e solta destroços. Na última nave do lado, a nave-mãe fica amarela, com "Nave-mãe exposta" e um aviso de 5 segundos |

Evento novo no contrato pede três coisas: a `Acao` em `cliente_nucleo`, o sinal em `LeitorDaLuta` e a conferência dele em `testes/conferir_luta.gd`.

## Tema Nebulosa e sons

- **Céu:** `sky_nebulosa.gdshader`, sem textura. O gás sai em um quarto da resolução; no Compatibility, que não tem essa passada, na tela inteira. Fica em `principal.tscn` e aparece atrás de todas as telas.
- **Naves:** `Casco` monta as malhas por código, uma por classe. O corpo tem a cor do lado, e os detalhes, a do tema. A base segue sendo disco para o jogador e quadrado para o rival.
- **Outro tema:** troque o ambiente e os materiais de `temas/nebulosa`. A cor do lado, a base e a silhueta não mudam.
- **Sons:** um por evento, menos o avanço, mais o fundo, o toque dos botões e o fim da luta. Ao pular a luta, só toca o do fim.
- **Som novo:** entra em `gerar_sons.js` e em `Sons.VOLUMES`. O CI gera de novo e falha se o arquivo versionado for outro.
- **Ajustes:** "Som" e "Clarões" ficam na primeira tela até existir a tela de Ajustes. Clarões reduzidos enfraquecem o pisca do casco, o escudo e a explosão.
- **Origem:** céu, malhas e sons são próprios, feitos por código, sem arquivo de terceiro. O código foi escrito com IA: declare na página da Steam, na L6.

## Câmera, nomes e controles da luta

- **Câmera:** enquadra as naves vivas, o mais perto que der, na parte da tela livre do painel e dos botões. Deitada, mostra a luta de lado, com o jogador à esquerda; em pé, mais de cima.
- **Nome e vida:** têm o mesmo tamanho a qualquer distância. `cliente_nucleo::arrumar` afasta os que se cobririam, e um fio liga à nave o que ficou longe dela.
- **Controles:** pausar, velocidade (1x, 2x e 0,5x) e pular. As animações seguem a velocidade e param na pausa. Ao pular, os tiros que faltavam não são desenhados.

## Arena e resultado

- **Caminho:** início, "Arena", "Desafiar", rival, luta, "Ver resultado", "Próximo rival". Voltar do resultado leva à Arena, e não à luta.
- **Antes da luta:** a tela mostra nome, nível e motivo da escolha do rival por 3 segundos, ou até "Começar". A frota dele só aparece quando a luta começa.
- **Resultado:** a frase, os números e o prêmio vêm do servidor. `cliente_nucleo::resumo` só escolhe os textos, com as chaves `FRASE_`, `FIM_`, `NUMERO_` e `RIVAL_`. Servidor sem esses campos: a tela mostra só o resto.
- **Uma luta por segundo:** se o servidor recusa com `lutas_demais`, a conexão espera 1,1 s e repete com a mesma `chave`. O jogador só vê "Procurando rival…".
- **Fim das 10 lutas:** "Próximo rival" vira "Treinar". Se a 11ª chega a ser pedida, a recusa oferece o treino.
- **Arena fechada:** a tela mostra a frase do servidor e o botão "Ir para a Academia".

## Treino e campo de provas

- **Treino:** "Treinar", na primeira tela e na Arena, abre as três forças. Cada uma leva à mesma batalha da Arena, com a frota do rival escondida até a luta começar. "Treinar de novo" repete a última força.
- **Campo de provas:** abre pela tela de treino. O jogador escolhe a sua frota e a rival entre as salvas do mesmo rank. Vaga vazia ou com nave faltando não luta, e a tela oferece copiar a que está na luta ou ajustar.
- **Lados trocados:** o resultado diz quem vence do outro lado, e o botão assiste a essa luta. O servidor manda as duas a cada pedido, e o app só guarda o resultado da segunda.
- **Sem `chave`:** repetir o pedido dá a mesma luta e não deixa rastro. A `chave` que a tela usa nas provas é só do app, para casar a resposta com o pedido.
- **Servidor mínimo:** não tem campo de provas. Use o do jogo.

## Abertura e Academia

- **Abertura:** sem conta, a primeira tela conta a história em três frases e pede o nome. Confirmado o nome, a lição 1 começa sem outro toque.
- **Luta guiada:** na lição 1, os avisos são "Destrua as naves", do começo à queda da última nave rival; "A nave-mãe ficou exposta", daí ao fim; e "Você venceu".
- **Até vencer a lição 1,** o próximo passo da Base é "Primeira luta". O app sabe disso por `VerEu`: conta de nível 1 sem experiência.
- **Academia:** a lista vem do servidor, com o que está concluído e o que abre cada lição. Errar volta à mesma pergunta; acertar mostra a explicação e abre a seguinte.
- **Ordem das respostas:** o servidor manda a certa primeiro. `cliente_nucleo::Academia` as embaralha uma vez por abertura do jogo, e o pedido leva o número do contrato.
- **`VerCampanha` com `so_academia` na Academia.** Sem ele, com a missão 18 aberta, a primeira chamada copia a frota do jogador para o Eco: só a tela da campanha chama assim. A Base usa `sem_copiar`.

## Base e abas

- **Próximo passo:** um só, na ordem da parte 23, escolhido por `cliente_nucleo::Passo` com o que o servidor diz que está aberto e feito. Um toque abre a lição, a missão, a Arena ou o treino; voltar passa pela lista de onde a tela sai. Com as 18 missões vencidas, o passo é a Arena.
- **Abas:** Base, Frota, Campanha, Treinar e Perfil. Deitada, ficam à esquerda; em pé, embaixo. Somem na luta e enquanto não há conta. A Academia fica em Treinar; som, clarões e "Outro aparelho", em Perfil.
- **Topo:** nome, rank, nível, experiência e moedas. A faixa do nível vem do servidor. Depois de luta que paga, o app busca o jogador de novo.
- **Frota em 3D:** a que está em uso no rank mais alto, parada, desenhada só quando muda.
- **Ainda não há:** relatório de defesa (R2), classificação e últimas lutas no Perfil (fase R) e temas (fase L).
- **Servidor mínimo:** não tem lições nem missões. A Base avisa, e o treino abre pela aba.

## Campanha

- **Lista:** capítulos, Faróis, missões e estrelas vêm do servidor. Missão fechada diz como abre: o nível, a missão anterior ou os dois.
- **Missão:** mostra a história, a dica, a frota inimiga e a melhor marca. O servidor usa a formação em uso no rank do capítulo, e "Preparar a frota" já abre a montagem nesse rank.
- **Resultado:** as estrelas da luta e o prêmio são os que o servidor disse. Vencida, o botão volta à campanha, que busca o que abriu.
- **O Eco copia na chegada.** Só as telas da campanha chamam `VerCampanha` sem `so_academia` nem `sem_copiar`; o resultado não chama. Sem formação do Ouro em uso, a missão 18 avisa e só deixa preparar a frota.
- **Tema:** todas as missões usam o Nebulosa até a L5.
- **Servidor mínimo:** não tem campanha. Use o do jogo.

## Outro aparelho

- **Levar:** o botão "Outro aparelho", na primeira tela, cria um código de 8 letras e números, que vale uma vez, por 10 minutos. O outro aparelho o digita em "Já tenho uma conta" ou na mesma tela. Minúscula, espaço e hífen servem.
- **Os dois seguem conectados.** O servidor dá um token a cada aparelho.
- **Se já houver conta no aparelho,** a tela pergunta antes de trocá-la, também quando o arquivo dela não abre. A conta daqui só sai depois que o servidor aceita o código; código errado não mexe nela.
- **Sem repetição sozinha:** se a resposta se perder, o código pode ter sido gasto. A conta daqui continua, e é preciso criar outro código.
- **Servidor mínimo:** não tem código. Use o do jogo.

## Montagem da frota

- **Quem decide:** `cliente_nucleo::Oficina` guarda o que está montado e recusa o que não cabe, com o mesmo código do servidor. A tela `frota` só desenha. Vale o que o servidor aceitar ao salvar.
- **Limites:** naves, encaixes, vagas e máximo de cada módulo vêm em `VerEu`. Servidor sem esses campos, como o mínimo: a tela avisa e não abre a montagem.
- **Toques:** escolher a nave e tocar no quadrante coloca ou move. Tocar em uma nave do cubo a escolhe, e "Tirar" a remove com o defletor dela.
- **Mudança por salvar** fica na memória, por vaga, até fechar o jogo. "Usar na luta" salva antes de ativar.
- **Sem rede:** com a frota já carregada, dá para montar. Salvar mostra o aviso e deixa tentar de novo.
- **Frase de recusa:** `MONTAGEM_<código>` em `pt_BR.csv`. Código novo sem frase reprova o teste do núcleo.

## Evolução das peças

- **Onde:** tela Frota, botão "Evoluir peças". Escolher a peça mostra nível, atributos e o botão de liberar ou subir.
- **Custos:** `VerEu` traz as 18 peças, com o custo de cada nível e os atributos possíveis. Servidor sem esse campo: a tela avisa e não abre a evolução.
- **Dois toques:** `ClienteDoJogo` só tem uma mudança a caminho por vez. O pedido diz o nível a que a peça chega, e por isso repetir, sozinho ou pelo jogador, não cobra de novo. Quando a peça muda de nível, o botão só volta depois de 0,8 s sem toque: um toque que sobrou não compra o nível seguinte.
- **Trocar:** é na hora e grátis. Tocar em uma arma que a nave já usa em outro nível troca as duas de lugar. O que repetiria atributo, ou tiraria a arma do nível 1, fica desligado.
- **Falhou:** a tela mostra o motivo e pergunta ao servidor como a peça ficou.
- **Frase de recusa:** `RECUSA_<código>` em `pt_BR.csv`. O teste do núcleo reprova código sem frase.

## Criar uma tela

1. Cena e script em `godot/telas`, com o script herdando de `Tela`.
2. O nome dela em `Tela.Nome`, e a cena em `Principal.CENAS`.
3. Para trocar: `pediu_tela.emit(Nome.BATALHA)`, `pediu_voltar.emit()` ou `pediu_troca.emit(Nome.RESULTADO)`, que tira a tela atual do caminho de volta. A tela que sai é desligada do `Servidor` na hora: uma resposta atrasada tomaria o foco da nova. Uma tela não conhece a outra.

Tamanho de letra, margem e cor que se repetem vão para `temas/interface.tres`, como variação de tipo (`Titulo`, `Aviso`), e não para a cena.

## Conferir sem janela

A cada evento, o teste confere o desenho e o som dele. Também aperta pausar, velocidade e pular, e falha se uma placa cobrir outra em mais de 1% dos quadros. No fim, compara com o arquivo a vida de cada peça e a quantidade de eventos de cada tipo.

Com o servidor mínimo no ar, na raiz do repositório:

```sh
godot --headless --path app/godot --import
godot --headless --path app/godot --fixed-fps 60 res://testes/conferir_luta.tscn -- --casos=42,7 > luta.txt
node app/godot/testes/conferir_vidas.js luta.txt server/crates/servidor_minimo/testes/vidas.jsonl 2
```

Contra o servidor de verdade, o CI cria a conta pela abertura, abre o jogo de novo, treina, derruba o HTTPS e tenta outra vez com a mesma `chave`. As opções estão no começo de `conferir_luta.gd`.

`testes/conferir_frota.tscn` monta a frota apertando os botões, contra o servidor de verdade. No fim, o CI compara as formações que ficaram no servidor.

`testes/conferir_evolucao.tscn` libera, sobe e troca atributos, com dois toques em cada compra. A conta precisa de 270 moedas, que `testes/dar_moedas.sql` põe em banco de teste. No fim, o CI compara as peças e o que foi cobrado.

`testes/conferir_desafio.tscn` luta as 10 com prêmio do dia e pede a 11ª. A conta precisa da lição 1 vencida. No fim, o CI compara os rivais da tela com os do banco.

`testes/conferir_treino.tscn` treina nas três forças, copia uma frota para a vaga vazia e a põe no campo de provas, dos dois lados. Roda depois de `conferir_frota`. No fim, o CI confere no banco que só os três treinos ficaram, sem prêmio.

`testes/conferir_academia.tscn` tem três modos: `--abertura=<apelido>` espera 30 s de leitura, cria a conta e assiste à luta guiada, tudo em menos de 1 minuto no relógio; sem opção, erra e acerta as lições 2 a 6; e `--fechada` vai da recusa da Arena à Academia. No fim, o CI confere no banco que cada lição pagou uma vez.

`testes/conferir_base.tscn -- --passo=<destino>:<número>` confere o próximo passo, o toque que leva a ele, as abas e o salvamento da frota com troca de tela e de vaga. O CI o roda com `licao:2`, `missao:1`, `arena`, `treino` e `missao:18`.

`testes/conferir_campanha.tscn` tem três modos: sem opção, da missão 1 fechando as outras ao Farol 1 aceso, com derrota, vitória, marca melhor e marca pior; `--sem-ouro`, a missão 18 sem o que copiar; e `--eco`, a cópia que não muda e as frotas de cada rank. `testes/campanha_de_teste.sql` prepara a conta, em banco de teste. No fim, o CI confere no banco as marcas, os prêmios e a cópia.

`testes/conferir_codigo.tscn` tem dois modos: `--gerar` cria o código, e `--entrar=<código> --comandante=<apelido>` erra um, entra com o certo e espera o apelido. Dois aparelhos na mesma máquina são duas pastas `HOME`.

O CI faz isso em todo PR e guarda as telas da luta no artefato `telas-da-luta`. No Windows, o workflow `Biblioteca do cliente no Windows` abre o jogo em uma janela e guarda `telas-da-luta-windows`. Script ou recurso novo gera `.uid` ou `.import`: versione junto. Se faltar algum, o CI falha e os entrega no artefato `arquivos-da-importacao`.
