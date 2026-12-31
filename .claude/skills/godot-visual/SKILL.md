---
name: godot-visual
description: Shaders, partículas, luzes, temas e desempenho gráfico da batalha 3D em Godot, com foco no renderizador Mobile do Android. Use ao criar efeito visual, céu, escudo, propulsor ou tema, ou quando a luta estiver abaixo de 30 quadros por segundo.
---

# Visual e desempenho

Partes adaptadas do Claude Code Game Studios (MIT): ver `docs/licencas-de-terceiros.md`.

O que cada evento mostra na tela e as escolhas de arte estão na parte 17 de `doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md`.

## Limites

- Android usa o renderizador Mobile, com Compatibility como opção para aparelho antigo. O efeito precisa funcionar nos dois ou ter uma versão simples.
- No Compatibility não há shader de computação nem rastro de partícula. No Mobile, até 8 luzes Omni e 8 Spot por malha. Limites a conferir na documentação do Godot 4.7.
- Textura em ASTC, com ETC2 como alternativa. Instalação de até 150 MB.

## Shader

- Linguagem do Godot (`.gdshader`), em `app/godot/`, um por arquivo, com nome `<tipo>_<uso>.gdshader`: `sky_nebulosa`, `spatial_escudo`.
- Parâmetro com `uniform` e dica (`source_color`, `hint_range`), para o tema trocar a cor sem mudar o shader.
- Poucas leituras de textura, nenhuma dentro de laço. O que puder, calcule no vértice.
- Transparência sobreposta custa caro no celular: escudos e explosões pequenos na tela e curtos.
- Leitura da tela (`hint_screen_texture`) e pós-processamento só com medida que justifique.

## Partículas e malhas

- Tiros e estrelas repetidos em `MultiMeshInstance3D`; um material por tema.
- Defina teto total de partículas e reduza no Android. Vida curta e `visibility_aabb` ajustado.
- Clarão e tremor respeitam a opção de reduzir.

## Medir

1. Use sempre a mesma luta de Ouro gravada, com 12 peças em campo.
2. Meça com o profiler no aparelho, antes e depois. Mude uma coisa por vez.
3. Relate aparelho, renderizador, quadros por segundo e o que mudou. Sem aparelho, é estimativa: diga isso.

Arte de terceiro ou feita por IA: registre origem e licença. A Steam exige declarar arte de IA vista pelo jogador.
