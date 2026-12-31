---
paths:
  - "app/**"
---

# Regras de Godot em `app/`

O geral está no `CLAUDE.md`. O Rust do cliente segue `.claude/rules/rust.md`. Partes adaptadas do Claude Code Game Studios (MIT): ver `docs/licencas-de-terceiros.md`.

## O que vai em cada linguagem

- **Rust (`app/rust`):** rede, sessão, regras recebidas, leitor de eventos e estado das telas.
- **GDScript (`app/godot`):** animação, botões, som e a ponte com o plugin de compras do Google. Se o script decide algo do jogo, o lugar dele é o Rust.

## GDScript

- Tipo explícito em variável, parâmetro, retorno e array (`Array[Node3D]`).
- Classe em `PascalCase`; função, variável e sinal em `snake_case`; constante em `MAIUSCULAS`; membro interno com `_`. Nomes em português.
- Chamada direta desce para o filho; sinal sobe para o pai. Conecte sinais no código, em `_ready()`.
- Guarde referência de nó com `@onready`; não procure nó dentro de `_process`.
- Desligue `_process` quando o nó não tem trabalho. Reaproveite tiros e efeitos em vez de criar e apagar.
- Depois de `await`, confira se o nó ainda existe.
- Autoload só para o que é global.
- Sintaxe do Godot 4: nada de `yield()` nem `connect()` com nome em texto.

## Limites do cliente

- O app nunca calcula dano, vencedor nem prêmio. O leitor de eventos só entrega o que recebeu.
- Limites e custos vêm do servidor. Conferir a montagem na tela é ajuda; quem decide é o servidor.
- Pedido de luta repetido usa a mesma `chave`.
- Endereço do servidor em arquivo de configuração.
- Texto de tela em `app/godot/textos`. Informação dada por cor também tem símbolo ou texto. Botão com pelo menos 48 dp.

## Extensão em Rust

- Godot 4.7.2 e gdext 0.5.6. Atualizar um exige conferir o outro e repetir os critérios do protótipo.
- Biblioteca compilada vai para `app/godot/bin/`, fora do Git. O arquivo `.gdextension` aponta para `res://bin/`: caminho com `..` não é aceito na exportação.

## Arquivos do editor (`.tscn`, `.tres`, `.uid`)

- Prefira alterar pelo editor. Se editar o texto à mão:
  - não mude `format=`, não repita `id` e não invente `uid://`;
  - ao copiar um nó, retire o `unique_id=` da cópia;
  - depois, rode a importação sem janela e abra a cena uma vez.
- O `.uid` é versionado e anda junto com o script ou shader ao mover ou renomear.

## Busca

O ripgrep não tem o tipo `gdscript`. Use `glob: "*.gd"`.
