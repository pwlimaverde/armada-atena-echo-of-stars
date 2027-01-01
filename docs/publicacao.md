# Publicar o servidor

Como pôr o jogo no ar em uma máquina com Docker, trocar de versão e voltar. **Nada é compilado nela:** ela só baixa imagens prontas.

```
app ──► entrada (Caddy) ──h2c──► servidor ──► banco (PostgreSQL 16)
        127.0.0.1:8480           sem porta     sem porta, sem internet
```

A entrada repassa só os métodos do jogo; o resto recebe 404. `/saude` responde só na porta local.

Uma instalação nova escuta só na própria máquina. O [HTTPS público](#https-público) é ligado à parte.

## Regras

- **A máquina tem outros sistemas em produção.** Use só o `publicar.sh` ou `docker compose -p armada-atena`. Nada de `docker system prune`, reiniciar o Docker ou mexer em proxy, regra de firewall ou contêiner alheio.
- **Recursos:** o jogo tem teto de 768 MB somados (banco 384, servidor 256, entrada 128). Se faltar memória na máquina, ele é o primeiro a cair (`oom_score_adj` 1000); se faltar processador, cede a vez.
- **Disco:** com menos de 15 GB livres (`DISCO_MINIMO_GB`), o `publicar.sh` avisa e não copia nem publica.
- **Segredos:** ficam só no `.env` da pasta do jogo, com permissão 600. Perder o `.env` é perder o acesso ao banco.
- **Dois usuários no banco:** `armada` administra e só o `publicar.sh` o usa; o servidor entra como `armada_api`, sem superpoder. Cada publicação confere isso, e a primeira converte a instalação antiga.

## Primeira vez

Precisa de Docker com Compose 2.24 ou mais novo, `curl`, `openssl` e `flock`.

1. **Confira a folga e a porta.** O segundo comando não pode mostrar nada. Se mostrar, troque `PORTA_LOCAL` no `.env` depois do passo 2.

   ```sh
   free -m; df -h /
   ss -ltnH | grep ':8480 '
   docker ps --format '{{.Names}} {{.Status}}' | sort > ~/antes.txt
   ```

2. **Copie os arquivos** para uma pasta fora do repositório e crie o `.env`:

   ```sh
   JOGO=<pasta do jogo>
   install -d -m 700 "$JOGO"
   cp -r publicacao/. "$JOGO"/
   cd "$JOGO" && ./publicar.sh iniciar
   ```

3. **Prenda a entrada** com o [firewall do jogo](#firewall-do-jogo): `./firewall.sh instalar`.

4. **Publique,** como abaixo, e confira que os outros contêineres continuam iguais.

## Publicar uma versão

1. **Ache o digest.** Cada commit da `develop` que muda `server/` gera uma imagem. De qualquer máquina com Docker:

   ```sh
   docker buildx imagetools inspect ghcr.io/pwlimaverde/armada-atena-servidor:sha-<commit> --format '{{.Manifest.Digest}}'
   ```

   Etiqueta muda de lugar; digest, não. Por isso o roteiro só aceita digest.

2. **Publique:**

   ```sh
   ./publicar.sh publicar sha256:<digest>
   ```

   Ele baixa a imagem, copia o banco para `copias/`, troca o servidor e confere. Termina com `PUBLICADO`. O jogo fica alguns segundos fora do ar.

A conferência pede `/saude` e um método gRPC pela entrada, e olha se a imagem no ar é a pedida. Ela não cria conta nem grava nada. Para repeti-la: `./publicar.sh conferir`.

## Voltar à versão anterior

```sh
./publicar.sh voltar
```

Termina com `VOLTOU`, e o banco fica como está. Para avançar de novo, publique o digest da versão nova.

**Se a versão nova mudou as tabelas,** a anterior se recusa a iniciar, e o comando avisa depois de cerca de 1 minuto. Então:

```sh
./publicar.sh voltar --com-banco
```

**Isto perde o que os jogadores fizeram depois da publicação:** o banco volta à cópia tirada logo antes dela. O estado atual é copiado antes, em `copias/…-antes-de-voltar.dump`. Se o comando for interrompido, repita-o.

Só há uma versão anterior registrada. Para ir mais longe, publique o digest antigo; se as tabelas mudaram no caminho, ele não inicia.

## Outros comandos

| Comando | O que faz |
| --- | --- |
| `./publicar.sh estado` | Versão no ar, a anterior e os contêineres |
| `./publicar.sh registros` | As últimas 100 linhas de cada parte |
| `./publicar.sh copiar` | Copia o banco agora, em `copias/` |
| `./publicar.sh manutencao` | Copia o banco, confere disco, certificado e jogo, e renova o certificado se faltar pouco. Sai com erro se algo pedir atenção |
| `./publicar.sh testar-copia` | Prova que a cópia mais nova restaura, sem tocar no banco do jogo |
| `./publicar.sh agendar` | Roda a manutenção todo dia |
| `docker compose -p armada-atena stop` | Para o jogo sem apagar nada. `start` o devolve |
| `docker compose -p armada-atena stop entrada` | Fecha a porta pública na hora |

- Ficam as 10 cópias diárias mais novas e as 10 mais novas das outras. **Elas estão na mesma máquina:** a cópia diária fora dela é da R1.
- **Nunca use `down -v`:** apaga o banco.
- **Arquivo de `publicacao/` mudou no repositório:** repita o `cp` do passo 2, que não toca no `.env`, e publique o mesmo digest.

## Firewall do jogo

A entrada é a única parte exposta. O `firewall.sh` a impede de abrir conexão com qualquer lugar: a máquina, os outros sistemas e a internet. Ela só responde a quem chega. Na 8443, cada endereço pode ter até 64 conexões abertas.

| Comando (root) | O que faz |
| --- | --- |
| `./firewall.sh instalar` | Põe as regras e as repõe quando a máquina ou o Docker reinicia, pela unidade `armada-atena-firewall` |
| `./firewall.sh conferir` | Diz se todas estão no lugar |
| `./firewall.sh desinstalar` | Tira a unidade e as regras |

- **São quatro regras, todas da ponte `armada0`,** a rede externa do jogo. Nenhuma outra regra, cadeia ou política muda. Para ver: `iptables -S | grep armada0`.
- **Ao mudar a máquina,** guarde o estado antes, fora do repositório, e compare depois: `(umask 077; iptables-save > ~/antes.rules)`.
- **O ufw não fecha a 8443:** as portas do Docker passam por cima dele. Para fechá-la, pare a entrada ou desligue o HTTPS.

## HTTPS público

Ligado na máquina do jogo desde 31/12/2026. Abre a porta 8443 na internet. **Só o Paulo autoriza.** O certificado é de uma autoridade própria, criada na máquina, e o app aceita só essa. Não usa as portas 80 e 443, o DNS nem serviço de fora.

1. Instale o [firewall do jogo](#firewall-do-jogo). Sem ele, a porta não abre.
2. No `.env`, preencha `DOMINIO`, em minúsculas, e `ENDERECO_PUBLICO`, o IPv4 público da máquina. Isto ainda não abre nada. **O domínio não vai para o repositório, issue, PR nem registro do CI.**
3. Crie a autoridade, uma vez só:

   ```sh
   ./certificado.sh ca
   ```

   `ca/ca.pem` é o que o app embute, por secret do GitHub Actions. `ca/ca.key` **nunca sai da máquina:** quem a tiver pode se passar pelo servidor. Ela só vale para o nome do jogo. Trocar a autoridade deixa de fora todo app já instalado.
4. No `.env`, troque para `HTTPS_PUBLICO=sim` e publique de novo o digest que está no ar. A conferência passa a incluir a porta pública.
5. De outra rede, com o `ca.pem`:

   ```sh
   curl --cacert ca.pem -o /dev/null -w '%{http_code}\n' https://<domínio>:8443/      # 404: só os métodos do jogo respondem
   ```

6. Agende a [manutenção diária](#manutenção-e-restauração): `./publicar.sh agendar`. O certificado vale 90 dias e é renovado quando faltam 30; sem ela, ele vence e ninguém joga.

**No piloto não há autoridade reserva:** se `ca/ca.key` vazar ou se perder, cria-se outra e distribui-se um instalador novo.

### O que o app recebe

Dois secrets do GitHub Actions, para a compilação do app (D5). São secrets, e não variáveis, porque o registro do CI é público e os dois trazem o domínio.

| Secret | Conteúdo |
| --- | --- |
| `ENDERECO_DO_SERVIDOR` | O endereço completo, com `https://` e a porta |
| `CERTIFICADO_DA_AUTORIDADE` | O `ca/ca.pem`, em PEM. É o certificado público; a chave nunca sai da máquina |

Se um deles mudar, grave de novo sem mostrar o valor, com `gh secret set <nome>` lendo da entrada: `gh secret set CERTIFICADO_DA_AUTORIDADE < ca/ca.pem`. PR de fora não recebe secrets: a compilação precisa funcionar sem eles.

Para desligar, ponha `HTTPS_PUBLICO=nao` e publique de novo o mesmo digest.

## Manutenção e restauração

`./publicar.sh agendar` (root) grava `/etc/cron.d/armada-atena`, só do jogo. Todo dia, às 6h17, no fuso da máquina, ele copia o banco, renova o certificado se preciso e confere disco, firewall e jogo. O último resultado fica em `manutencao.log`; falha vai também para o registro do sistema, com a etiqueta `armada-atena`. Para desfazer, apague o arquivo.

**Uma vez por mês, prove que uma cópia serve:**

```sh
./publicar.sh testar-copia              # a mais nova, ou informe o arquivo
```

Ele restaura em um banco à parte, confere contas, lutas e saldos contra os movimentos de moedas e apaga o banco de teste. O jogo segue no ar, e o banco dele não muda. Termina com `RESTAURAÇÃO DE TESTE OK`.

## Aviso de queda

São duas consultas de fora, pela porta pública. Nenhuma tem custo nem roda na máquina do jogo.

| Quem consulta | Intervalo | O que prova | Aviso |
| --- | --- | --- | --- |
| UptimeRobot, **falta o Paulo criar a conta** | 5 minutos | A máquina e a entrada aceitam conexão | E-mail |
| [`vigia.yml`](../.github/workflows/vigia.yml), no GitHub Actions | 1 hora, e o GitHub pode atrasar várias | Entrada, certificado, servidor e banco | Issue |

### UptimeRobot

O plano gratuito aceita uso comercial, consulta portas a cada 5 minutos e avisa por e-mail, sem cartão ([preços](https://uptimerobot.com/pricing/) e [termos](https://uptimerobot.com/terms/), lidos em 01/01/2027).

1. Crie a conta gratuita em <https://uptimerobot.com> e confirme o e-mail.
2. Crie um monitor do tipo **Port**. No endereço, ponha o nome do servidor, sem `https://`; na porta, 8443; no intervalo, 5 minutos.
3. Marque o aviso por e-mail e salve. O monitor deve ficar "Up".
4. Não crie página pública de estado: ela pode mostrar o endereço. Ele também não vai para o repositório, issue nem PR.
5. Para provar o aviso sem parar o jogo, crie outro monitor igual, com uma porta fechada, como 8444. Quando o e-mail chegar, apague-o.

Ele só vê se a porta abre. Se o servidor ou o banco cair com a entrada de pé, quem percebe é o `vigia.yml`.

### GitHub Actions

- **O que confere:** pede `VerEu` com um token que não existe. Para recusar, o servidor consulta o banco. Assim, a resposta prova o mesmo que `/saude`, que é só local, e mais a entrada e o certificado.
- **Quando avisa:** se cinco tentativas falharem e outras cinco, em outro executor, também.
- **Como avisa:** abre a issue "Servidor do jogo fora do ar", atribuída ao Paulo, com o motivo e a região dos executores. É uma issue por queda, e a primeira consulta com resposta a fecha.

| Para | Comando |
| --- | --- |
| Consultar agora | `gh workflow run vigia.yml` |
| Provar o aviso, sem parar o jogo | `gh workflow run vigia.yml -f ensaio=true`; depois, consulte de novo para fechar a issue |
| Parar e voltar | `gh workflow disable vigia.yml` e `gh workflow enable vigia.yml` |

Só funciona com o arquivo na `develop`. Sem atividade no repositório por 60 dias, o GitHub desliga a agenda, e é preciso ligar de novo. Ao parar o jogo de propósito, pare antes os dois avisos.

## No PC, para testar

Com o Docker Desktop, dentro de `publicacao/` (não testado no Windows). Crie um `.env` com três linhas:

```
SENHA_BANCO=<letras e números>
SENHA_API=<outras letras e números>
IMAGEM_SERVIDOR=ghcr.io/pwlimaverde/armada-atena-servidor:develop
```

E suba tudo com um comando:

```sh
docker compose up -d --wait
```

`http://127.0.0.1:8480/saude` deve responder.
