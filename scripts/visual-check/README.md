# Verificação visual

Fotografa o Sonivitra em cenários fixos e compara duas versões, para mudanças
de código que não devem mudar nada na tela (reorganização, limpeza).

1. Gerar os cenários (presets, estilos de botão, espectro e progresso,
   efeitos de letra, ilha, barra e central):

   ```powershell
   cargo run --release -p sonivitra-storage --example visual_configs -- <cenarios>
   ```

2. Fotografar com cada versão do programa. A demonstração fica parada no
   tempo (`--demo-at`), cada janela é fotografada sobre um fundo liso e a
   central é percorrida por mensagens (o mouse não se mexe). Além do topo
   de cada página, a central é fotografada rolada: o fim da página do
   widget (`widget-end`) e o meio da aba da ilha (`island-mid`).
   `-NavPages` troca a lista; um item com três números só rola a página:

   ```powershell
   .\capture.ps1 -Exe ..\..\target\release\Sonivitra.exe -Configs <cenarios> -Out <antes> -Settings
   ```

3. Comparar. Cada imagem com diferença gera `<nome>-diff.png` com as mudanças
   em vermelho. Imagens com algo que anda pelo relógio (capa girando, brilho)
   aparecem como "varia" e devem ser conferidas a olho:

   ```powershell
   .\compare.ps1 -Before <antes> -After <depois> -Heat <diferencas>
   ```

Para outro tema, `-Extra` passa opções ao programa, por exemplo
`-Extra "--preview-appearance light"` (tema claro) ou `high-contrast`.

As janelas abrem por cima das outras por alguns segundos durante a captura.

Para ter a referência de uma versão anterior, compile-a numa cópia à parte
(`git worktree add <pasta> <commit>`) e fotografe com o executável dela.

Fundos translúcidos podem mostrar um pouco do que estava atrás da janela no
instante da foto. Uma diferença só no fundo, que some ao repetir a captura,
não é do código.
