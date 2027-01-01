# Licenças de terceiros

## Claude Code Game Studios

- **Origem:** <https://github.com/Donchitos/Claude-Code-Game-Studios>, commit `abc0de79d6ceb0b5d7aa693945849b3937afbe6a`.
- **O que foi adaptado:** trechos de `godot-gdscript-specialist.md`, `godot-shader-specialist.md`, `rules/scene-files.md` e `rules/ui-code.md`, traduzidos e reduzidos.
- **Onde está:** `.claude/rules/godot.md` e `.claude/skills/godot-visual/SKILL.md`.

```
MIT License

Copyright (c) 2026 Donchitos

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Bibliotecas do jogo

Vão dentro do pacote do Windows e do Android. No Windows, os avisos de todas ficam em `Licenças de terceiros.txt`, na pasta do jogo instalado: `app/ferramentas/juntar_licencas.js` o monta a partir do `app/rust/Cargo.lock`. Falta o do Android (D6).

| Biblioteca | Licença | Obrigação |
| --- | --- | --- |
| Godot 4.7.2 | MIT | Mostrar o aviso de copyright |
| gdext (`godot`) 0.5.6 | MPL-2.0 | Dizer onde está o código dela. Mudança em arquivo dela precisa ser publicada |
| `ring` 0.17 | Apache-2.0 e ISC | Incluir os avisos |
| `webpki-roots` 1 | CDLA-Permissive-2.0 | Incluir a licença |
| `tonic`, `tokio`, `uuid`, `thiserror` | MIT ou Apache-2.0 | Incluir os avisos |
