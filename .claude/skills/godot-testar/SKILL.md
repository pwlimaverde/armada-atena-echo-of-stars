---
name: godot-testar
description: Verifica o cliente em app/ por linha de comando e na tela, com testes do núcleo em Rust, extensão gdext, importação, erros de script, lutas gravadas, inspeção visual, exportação e teste em Android. Use depois de mudar Rust do cliente, script, cena, tela ou recurso do jogo.
---

# Testar o jogo

O executável do Godot pode não estar no `PATH`. Se `godot --version` falhar, pergunte o caminho ao Paulo; não instale. A versão é a 4.7.2. Na VPS, sem Godot, a prova é o job `jogo no Godot` do CI: veja as telas no artefato `telas-da-luta`.

## 1. Núcleo em Rust

O CI do PR roda formatação, clippy e testes de `app/rust`. Não compile no PC nem na VPS.

O teste principal do app é o leitor de eventos: 20 lutas gravadas, conferindo se a vida final entregue à cena é a do resultado. Use linhas de `doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl`, copiadas para uma pasta de teste. Teste também em 2x e com "pular": a vida final é a mesma.

## 2. Sem janela

Baixe a biblioteca do workflow `Biblioteca do cliente no Windows` e rode, na raiz:

```sh
gh run download <id> -n cliente-windows -D app/godot/bin
godot --headless --path app/godot --import
godot --headless --path app/godot --fixed-fps 60 res://testes/conferir_luta.tscn -- --casos=42   # com o servidor mínimo no ar
```

Leia a saída inteira: procure `ERROR` e `SCRIPT ERROR`, sem confiar só no código de saída. Classe Rust "não encontrada" costuma ser biblioteca antiga ou ausente em `bin/`.

## 3. Na tela

Abra a cena e veja. Confira:

- a tela em pé no celular e deitada no PC;
- texto longo sem corte, vindo de `app/godot/textos`;
- botões de 48 dp e cor sempre com símbolo ou texto;
- opção de reduzir clarões e tremor;
- sem internet: montar funciona e "Desafiar" explica o motivo.

Compare com o protótipo 12. Sem ver a tela, escreva "não conferido visualmente".

## 4. No aparelho

- **Preparar, no CI** (issue D6): alvo `aarch64-linux-android` no Rust, modelos de exportação do Godot, JDK 17 e o NDK da versão do Godot. O [guia do gdext](https://godot-rust.github.io/book/toolchain/export-android.html) lista as variáveis. No PC, basta o `adb` para instalar o APK; instalar algo pede autorização do Paulo.
- **Páginas de 16 KB:** o Google Play [exige](https://developer.android.com/guide/practices/page-sizes) a biblioteca alinhada e, a partir de 01/02/2027, não libera atualização sem isso. O NDK 28 ou mais novo já alinha; o 27 pede as opções de linker da página, e sem elas gerou 4 KB no teste de 30/12/2026. Confira com `llvm-readelf -lW`: `LOAD` com `0x4000`.
- **Teste o pacote de release,** não só o de depuração, e leia o `adb logcat` quando fechar sozinho.
- **Segundo plano:** saia e volte ao app, com e sem rede. Ele precisa reconectar sem fechar.
- **Meta RQ01** (30 quadros por segundo): só vale medida em um Android real. Emulador e PC não provam. Sem aparelho, isso vai para o que não foi testado.

Os critérios que aprovam o gdext estão em `docs/tarefas.md`.
