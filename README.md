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

Existem a documentação, o motor de referência em JavaScript, o protótipo, o esquema do banco, os dados da campanha e o workspace Rust de `server/`, com os crates `motor`, `contrato` e `api`, e o [servidor mínimo](server/crates/servidor_minimo/README.md) do protótipo de validação. O [cliente](app/README.md) anima uma luta recebida do servidor, em formas simples; ainda não há as outras telas. O trabalho está organizado em [issues](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues) e [fases](https://github.com/pwlimaverde/armada-atena-echo-of-stars/milestones). A ordem está no [roteiro dos testes](https://github.com/pwlimaverde/armada-atena-echo-of-stars/issues/101): página web, APK e Windows.

## Tecnologia

| Parte | Escolha |
| --- | --- |
| Motor e servidor | Rust (tokio, axum, tonic), um só para todos os clientes |
| Jogo (Windows e Android) | Godot 4.7, com a lógica em Rust (gdext) |
| Comunicação | gRPC sobre HTTP/2, com contrato Protobuf compartilhado |
| Banco de dados | PostgreSQL 16 |

A batalha é calculada só no servidor; o jogo apenas desenha os eventos recebidos. O cliente em gdext ainda depende do [protótipo de validação](docs/tarefas.md#protótipo-de-validação).

## Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `server/` | Rust: motor de batalha, contrato, API e banco |
| [`app/`](app/README.md) | Cliente para Windows e Android: `rust/` (lógica) e `godot/` (cenas) |
| [`docs/`](docs/) | [Arquitetura](docs/arquitetura.md), [tarefas](docs/tarefas.md), [agentes e skills](docs/agentes.md) e [desenvolvimento na VPS](docs/vps.md) |
| [`doc_dev/`](doc_dev/) | [Norma de trabalho](doc_dev/padrao_de_desenvolvimento.md) e [especificações iniciais](doc_dev/planejamento_inicial/), estas só para referência |

## Protótipo

Abra `doc_dev/planejamento_inicial/referencia/prototipo_12.html` no navegador. O 3D precisa de internet; sem ela, há um mapa 2D.

## Referência em JavaScript

Requer Node.js. Rode na raiz do repositório; `doc_dev/` é só leitura:

```sh
# Mostrar as constantes do jogo
node server/crates/motor/referencia/gerar_casos_de_teste.js constantes

# Gerar 5.000 casos de teste (não versionar)
node server/crates/motor/referencia/gerar_casos_de_teste.js 5000 > casos.jsonl

# Medir o equilíbrio
node server/crates/motor/referencia/simulador_de_equilibrio.js 2000
```

## Roteiro

1. Protótipo em uma página (pronto)
2. Validar a diversão com 5 a 10 pessoas
3. Motor em Rust
4. Servidor, publicado na VPS com Docker
5. Jogo em Godot: piloto no Windows, ajustes e APK para Android
6. Ranking real
7. Teste fechado
8. Lançamento

As fases 2 e 3 podem andar juntas.

## Fluxo de trabalho (Git Flow)

Tarefa é issue, entrega é PR, e o Rust só é compilado no GitHub Actions. O passo a passo está em [CONTRIBUTING.md](CONTRIBUTING.md).

| Branch | Uso |
| --- | --- |
| `main` | Versões publicadas, com tag |
| `develop` | Padrão: integração do desenvolvimento |
| `feature/*` | Uma issue por branch, saindo de `develop` |
| `release/*` | Preparação de versão, indo para `main` e `develop` |
| `hotfix/*` | Correção urgente, saindo de `main` |
