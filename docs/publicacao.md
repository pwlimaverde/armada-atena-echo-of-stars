# Publicar o servidor

Como pôr o jogo no ar em uma máquina com Docker, trocar de versão e voltar. **Nada é compilado nela:** ela só baixa imagens prontas.

```
app ──► entrada (Caddy) ──h2c──► servidor ──► banco (PostgreSQL 16)
        127.0.0.1:8480           sem porta     sem porta, sem internet
```

Hoje o jogo escuta só na própria máquina. O [HTTPS público](#https-público-desligado) está desligado, e o plano aprovado para ele ainda não foi implementado.

## Regras

- **A máquina tem outros sistemas em produção.** Use só o `publicar.sh` ou `docker compose -p armada-atena`. Nada de `docker system prune`, reiniciar o Docker ou mexer em proxy, firewall ou contêiner alheio.
- **Recursos:** o jogo tem teto de 768 MB somados (banco 384, servidor 256, entrada 128). Se faltar memória na máquina, ele é o primeiro a cair (`oom_score_adj` 1000); se faltar processador, cede a vez.
- **Segredos:** a senha do banco fica só no `.env` da pasta do jogo, com permissão 600. Perder o `.env` é perder o acesso ao banco.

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

3. **Publique,** como abaixo, e confira que os outros contêineres continuam iguais.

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
| `docker compose -p armada-atena stop` | Para o jogo sem apagar nada. `start` o devolve |

- As 10 cópias mais novas ficam. **Elas estão na mesma máquina:** a cópia diária fora dela é da R1.
- **Nunca use `down -v`:** apaga o banco.
- **Arquivo de `publicacao/` mudou no repositório:** repita o `cp` do passo 2, que não toca no `.env`, e publique o mesmo digest.

## HTTPS público (desligado)

**Plano aprovado pelo Paulo em 31/12/2026, ainda não implementado** (R1, e D5 e W1 no app):

- **Endereço:** um subdomínio de um domínio que o Paulo já tem, até ele criar o definitivo. O nome não vai para o repositório.
- **Porta:** 8443, atendida só pela entrada do jogo. O Paulo autorizou abri-la só para o jogo. O proxy e o DNS que já existem na máquina não são alterados.
- **Certificado:** de uma autoridade própria do jogo. A chave dela fica só na máquina que publica, e o app fixa o certificado da autoridade, sem depender das raízes públicas.
- **Compilação:** o endereço e o certificado da autoridade entram no app por variável do GitHub Actions. A chave não vai para o GitHub.

A segurança do plano está em avaliação. **Até a R1, deixe `DOMINIO` vazio:** os arquivos de `publicacao/` e a imagem da entrada ainda são os da proposta anterior, com certificado por DNS no DuckDNS, que foi descartada.

## No PC, para testar

Com o Docker Desktop, dentro de `publicacao/` (não testado no Windows). Crie um `.env` com duas linhas:

```
SENHA_BANCO=<letras e números>
IMAGEM_SERVIDOR=ghcr.io/pwlimaverde/armada-atena-servidor:develop
```

E suba tudo com um comando:

```sh
docker compose up -d --wait
```

`http://127.0.0.1:8480/saude` deve responder.
