# Instalador para Windows

O jogo em um `.exe` para instalar à mão, sem Steam, Rust nem Godot. Quem o gera é o workflow `Instalador para Windows`, em todo PR que muda o app e na `develop`.

O endereço do servidor e o certificado da autoridade vão dentro dele ([de onde vêm](publicacao.md#o-que-o-app-recebe)). Como o repositório é público, **o artefato sai cifrado**, com a senha do secret `SENHA_DO_INSTALADOR`. Não publique o arquivo decifrado em issue, PR ou Release.

## Baixar e decifrar

Precisa do `gh` e do `openssl`, que no Windows vem com o Git (use o Git Bash). Ponha a senha em um arquivo fora do repositório:

```sh
gh run list --workflow instalador-windows.yml --branch develop --status success --limit 3
gh run download <id> -n instalador-windows-cifrado -D <pasta>
cd <pasta>
sha256sum --check *.sha256
openssl enc -d -aes-256-cbc -pbkdf2 -iter 600000 -pass file:<arquivo da senha> \
  -in Armada-Atena-*.cifrado -out Armada-Atena-instalador.exe
```

A conferência precisa dizer `OK` ou `SUCESSO`, e a soma precisa ser a do resumo da execução no GitHub. **Se não for, não abra o arquivo:** a cifra sozinha não acusa adulteração.

`bad decrypt` quer dizer senha errada. O artefato dura 30 dias; depois, rode o workflow de novo, com `gh workflow run instalador-windows.yml`.

## Instalar

1. Abra o `.exe`. Ele não é assinado, porque o certificado é pago: se o Windows mostrar "O Windows protegeu o computador", clique em "Mais informações" e em "Executar assim mesmo".
2. Siga as telas. Não pede administrador: instala só para quem está no Windows, em `%LOCALAPPDATA%\Programs\Armada Atena`.
3. Abra pelo menu Iniciar. Precisa do Windows 10 ou 11 de 64 bits.

- **Versão nova:** instale por cima. A conta continua.
- **Desinstalar:** pelas Configurações do Windows. A conta fica em `%APPDATA%\Armada Atena`; apagar essa pasta perde a conta.
- **Em silêncio:** `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`.

## O que o CI prova

- O endereço e a autoridade entraram na biblioteca; os testes do projeto, não. Nada pede o runtime do Visual C++. O instalador tem até 150 MB (RQ03).
- Em outra máquina, sem Rust nem Godot, ele instala em silêncio, abre pelo atalho, fecha sem erro e desinstala sem apagar a conta. As fotos ficam no artefato `telas-do-instalador-windows`.
- O jogo instalado alcança o servidor de verdade, com uma conta que não existe: ele a recusa e nada é gravado. **Servidor fora do ar deixa este workflow vermelho.**
- Um `override.cfg` ao lado do executável [troca o servidor](../app/README.md#servidor-e-conta).

O executor não tem placa de vídeo: o CI não prova desempenho nem som. PR de fora não recebe os secrets; o instalador dele usa um endereço de teste, com a senha `teste`.

## Trocar a senha

```sh
openssl rand -hex 32 | tr -d '\n' > <arquivo da senha>     # fora do repositório, com permissão 600
gh secret set SENHA_DO_INSTALADOR < <arquivo da senha>
```

Os artefatos antigos continuam abrindo só com a senha antiga. Se ela vazar, apague-os.
