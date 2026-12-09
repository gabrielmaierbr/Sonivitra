# Sonivitra — Plano de desenvolvimento

**Revisão 2 · 9 de dezembro de 2026 · Windows 11 · Rust nativo · GPLv3**

O Sonivitra exibe o que está tocando em widgets independentes, com espectro em tempo real, capa, informações da faixa e letras opcionais. A experiência principal acontece na área de trabalho. A primeira versão pública deve incluir suporte à barra de tarefas se os testes de integração forem aprovados.

## 1. Compromissos do produto

- Priorizar acabamento visual, fluidez e legibilidade. Adotar o Fluent Design e respeitar as preferências de acessibilidade do Windows.
- Permitir **até quatro widgets no total**, somando área de trabalho e barra de tarefas. Cada widget acompanha uma fonte ativa por vez.
- Usar Rust com APIs nativas do Windows. Dispensar navegador, WebView, Tauri, Electron e programas auxiliares para modificar o Explorer.
- Distribuir gratuitamente, com código aberto sob GPLv3. Buscar uma única distribuição portátil em ZIP.
- Manter o funcionamento principal offline, sem conta e sem telemetria. Consultas externas de letras são opcionais.
- Testar primeiro o Spotify Desktop e os players locais. Incluir Apple Music nos testes de independência. YouTube e outros usos no navegador têm prioridade secundária.

**Como ler o plano.** Os compromissos acima orientam o produto. Os valores de animação, critérios de seleção automática e escolhas internas abaixo são propostas iniciais ajustáveis após os testes. A reserva de espaço na barra e a integração com o papel de parede ainda precisam de validação no Windows real.

## 2. Escopo da primeira versão pública

| Entrega | Critério para publicar |
|---|---|
| Área de trabalho | Obrigatória. Permanecer visível com `Win + D`, atrás das janelas normais e sem entrada própria no alternador de janelas. |
| Fontes e visualização | Obrigatórias. Seleção por aplicativo, espectro, capa e metadados quando disponíveis, funcionamento independente de até quatro widgets. |
| Configuração | Obrigatória. Criação guiada, presets, edição livre dos componentes, prévia ao vivo e persistência local. |
| Desempenho | Obrigatório. Medir memória, fluidez e suspensão por monitor em uma máquina de referência. |
| Barra de tarefas | Alvo da primeira versão. Liberar cada modalidade somente após os testes da seção 4. |
| Letras e romanização | Incluir os recursos validados quanto a disponibilidade, permissões, qualidade e consumo. A indisponibilidade de letras não deve interromper o widget. |
| Portabilidade | Validar em instalação limpa. Só anunciar como totalmente portátil se todos os recursos distribuídos funcionarem sem instalação prévia de componentes adicionais. |

## 3. Criação e ciclo de vida dos widgets

1. Selecionar **Criar widget**, escolher área de trabalho ou barra, monitor e preset.
2. Escolher o aplicativo ou o conjunto de aplicativos permitidos.
3. Ajustar aparência e comportamento com prévia ao vivo. Abrir o editor avançado para reorganizar os elementos.
4. Salvar com nome próprio. Permitir duplicar, editar, ocultar e excluir.

**Limite inicial.** Cada instância salva ocupa uma das quatro vagas, inclusive quando oculta. Presets e prévias não contam. Ao atingir o limite, bloquear criação, duplicação e importação como nova instância. Oferecer a aplicação do preset a um widget existente, com confirmação antes de substituir suas configurações.

### Seleção da fonte

| Modo | Regra |
|---|---|
| Fixa | Acompanhar exclusivamente o aplicativo escolhido. Se o Spotify fechar, um vídeo do navegador não assume seu lugar. |
| Automática filtrada | Considerar apenas os aplicativos marcados pelo usuário, sem lista de prioridade. |
| Automática geral | Acompanhar a sessão de mídia ativa indicada pelo Windows. |

Na seleção filtrada, manter a fonte atual enquanto estiver tocando. Se ela parar, escolher a sessão permitida que iniciou a reprodução mais recentemente. Se a associação entre processo e sessão for ambígua, oferecer seleção manual e evitar mostrar dados de outro aplicativo.

**Exemplo de uso.** Dois widgets no desktop acompanham Spotify e Apple Music separadamente. Um terceiro mostra o espectro do Spotify na barra. O quarto exibe informações do player local. Fechar o Spotify oculta apenas os dois widgets vinculados a ele.

### Estados visuais

- **Reproduzindo** — atualizar apenas os elementos em movimento.
- **Pausado** — suavizar a queda do espectro e manter as informações visíveis por padrão.
- **Troca de faixa** — tolerar perdas breves de metadados para impedir que o widget pisque.
- **Fonte encerrada** — se não houver outra fonte elegível, reduzir a opacidade até zero em aproximadamente 400 ms, liberar a área de cliques e suspender o desenho. Reaparecer suavemente quando a fonte retornar.
- **Sem metadados** — manter o espectro quando houver áudio disponível. Ocultar campos ausentes.

## 4. Integração com o Windows

### Área de trabalho

O widget deve permanecer junto ao papel de parede, sem botão de minimizar, item na barra ou presença no `Alt + Tab`. A janela de configurações continua sendo uma janela normal. Oferecer bloqueio de posição e passagem de cliques, com acesso ao editor pela bandeja do sistema.

Prototipar a integração com a camada do desktop e testar `Win + D` repetidamente, reinício do Explorer, troca de papel de parede, áreas de trabalho virtuais, mudança de DPI e reconexão de monitores. Isolar qualquer dependência de comportamento interno do Windows em um módulo substituível.

### Barra de tarefas

O widget usa **100% da altura útil da barra horizontal**. O usuário escolhe monitor, posição, largura fixa ou adaptável, limites mínimo e máximo e margens internas. Medir em unidades independentes de DPI e recalcular ao mudar de monitor.

| Modalidade | Quem controla o espaço | Comportamento |
|---|---|---|
| Sobreposição | Sonivitra acompanha os espaços livres | Uma janela sem bordas ocupa uma região disponível. Quando faltarem pixels, compactar ou ocultar o conteúdo antes de cobrir controles do sistema. |
| Espaço reservado | A barra precisa reconhecer a região ocupada | Os ícones do Windows se reorganizam para respeitar a largura solicitada. Validar se essa reserva é viável sem programas externos. |
| Uso combinado | Reserva externa e conteúdo flexível interno | Sobrepor a superfície visual dentro da região reservada. O conteúdo pode crescer ou encolher sem deslocar os ícones a cada mudança de faixa. |

**Exemplo do modo combinado.** O usuário reserva 320 unidades de largura. O conteúdo ocupa de 120 a 320 conforme a faixa. Uma faixa curta deixa parte da reserva livre. Uma longa usa toda a região e, se necessário, aplica reticências ou rolagem. A reserva continua com 320. Oferecer alinhamento à esquerda, ao centro ou à direita dentro dela.

Permitir também que widgets distintos usem os dois modos simultaneamente. Calcular primeiro as áreas reservadas e depois distribuir as sobreposições nos espaços restantes. Ao fechar a fonte, liberar a reserva após a transição por padrão, com opção de mantê-la para evitar movimentação dos ícones.

**Condição técnica.** Não há uma solução pública já validada neste projeto para reservar uma região dentro da barra moderna. Uma AppBar adjacente reserva uma faixa adicional da tela e não satisfaz o requisito. O protótipo precisa demonstrar que os ícones realmente respeitam a região. A sobreposição isolada não pode ser apresentada como reserva.

**Teste de aprovação da barra**

- Abrir aplicativos até faltar espaço e verificar acesso ao Iniciar, ícones, bandeja, relógio e menus.
- Alternar alinhamento, ocultação automática, monitor, escala e tamanho da barra. Verificar também mudanças de orientação quando disponíveis.
- Combinar dois widgets na mesma barra e testar títulos curtos e longos, pausa, fechamento e retorno da fonte.
- Reiniciar o Explorer e encerrar o Sonivitra. Confirmar restauração do espaço e ausência de regiões invisíveis que interceptem cliques.
- Funcionar com o Windows padrão. TranslucentTB, Windhawk e StartAllBack não são dependências nem requisitos de teste da primeira versão.

Se apenas a sobreposição passar, entregar esse modo e manter a reserva e o combinado em desenvolvimento. Se nenhum modo passar, publicar primeiro o desktop e informar a limitação.

## 5. Design e personalização

### Identidade oficial — Sonivitra v3

Usar o [pacote de identidade v3](Sonivitra-identidade-v3.zip) como referência oficial do aplicativo. A [prévia nos temas claro e escuro](Sonivitra-v3/previa.png) mostra a aplicação aprovada. Manter o quadrado índigo com cantos arredondados, a borda iluminada e o S branco com barras de equalizador nas extremidades. As versões 1 e 2 ficam apenas como histórico.

| Arquivo aprovado | Uso no projeto |
|---|---|
| [Sonivitra.ico](Sonivitra-v3/Sonivitra.ico) | Incorporar as 17 resoluções ao executável e usar o recurso nas janelas, na bandeja do sistema e nos atalhos. |
| [simbolo.png](Sonivitra-v3/simbolo.png) | Usar o símbolo isolado na navegação e nas apresentações do aplicativo. |
| [logo-fundo-claro.png](Sonivitra-v3/logo-fundo-claro.png) e [logo-fundo-escuro.png](Sonivitra-v3/logo-fundo-escuro.png) | Selecionar o logotipo horizontal conforme a luminosidade da superfície na tela Sobre, na apresentação inicial e na documentação. |

Preservar as proporções e cores originais da marca. A paleta dinâmica da capa altera os widgets, sem recolorir o ícone do Sonivitra ou substituir a identificação do player de origem.

### Tipografia

O logotipo v3 usa **Segoe UI Variable Display Semibold**. A interface usa **Segoe UI Variable** do Windows via DirectWrite. Manter o logotipo fornecido no pacote. Para textos editáveis, seguir a [escala tipográfica do Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) e respeitar a escala de texto escolhida pelo usuário.

| Uso | Variação e peso | Tamanho inicial em unidades independentes de DPI |
|---|---|---|
| Título da página | Display Semibold | 28 |
| Títulos de seção e nome da faixa no desktop | Display Semibold | 20 |
| Navegação, controles e artista | Text Regular | 14 |
| Álbum, tempos e informações auxiliares | Small Regular | 12 |

Esses tamanhos são pontos de partida para o protótipo. Nos widgets, permitir alterar fonte, peso e tamanho por elemento. Usar fontes complementares do sistema para caracteres ausentes e testar japonês, mandarim, coreano e romanização.

### Direção visual da interface

**Central de configurações.** Usar Fluent Design com Mica na janela principal, navegação lateral recolhível e cartões de tons neutros. Concentrar o azul-violeta da marca na seleção ativa e nas ações principais. Reservar a borda luminosa para o ícone. Evitar reflexos espelhados, contornos brilhantes em todos os controles e o acabamento Aero.

**Editor.** Manter a prévia do widget no centro, a lista de elementos à esquerda e as propriedades do item selecionado à direita. Alternar entre fundos claro e escuro sem perder a seleção. Exibir guias de alinhamento durante o movimento.

**Widget padrão Fluent.** Posicionar a capa arredondada à esquerda, título e artista à direita e o espectro abaixo. Usar a paleta da capa nos destaques e uma superfície Acrylic discreta quando compatível. Na barra, preservar altura integral e priorizar capa, título e espectro conforme o espaço disponível.

**Acessibilidade.** Acompanhar os temas claro, escuro e de alto contraste. Usar fundo sólido quando a transparência estiver desabilitada. Garantir foco visível, navegação por teclado e redução de movimento.

### Personalização

**Edição guiada.** Começar com presets Fluent, Minimal, Spectrum e Ambient. Expor controles simples de tamanho, cores, conteúdo e efeitos. Permitir salvar, importar e exportar presets sem credenciais.

**Editor avançado.** Arrastar, redimensionar e reorganizar cada componente. Incluir camadas, alinhamento, encaixe, bloqueio, posição numérica, ancoragem, desfazer e refazer. Reutilizar o mesmo renderizador na prévia e no widget.

| Componente | Controles |
|---|---|
| Capa | Quadrada, arredondada com raio ajustável, circular ou oculta. Tamanho, sombra e brilho ambiente. |
| Metadados | Título, artista e álbum independentes. Tipografia, alinhamento, limites de linhas e rolagem. |
| Aplicativo de origem | Ícone e nome, somente ícone, somente nome ou oculto. |
| Espectro | Barras, barras espelhadas e curva suave. Bandas, espaçamento, sensibilidade, suavização e picos. |
| Reprodução | Progresso, tempos e controles disponíveis na sessão de mídia. |
| Cores | Tema do sistema, destaque do Windows, wallpaper do monitor, capa do álbum ou paleta manual. Permitir substituição por elemento. |
| Letras | Linhas visíveis, hierarquia tipográfica, destaque, desfoque, rolagem e romanização opcional. |

Extrair a paleta quando a capa ou o wallpaper mudar. Garantir contraste e interpolar as cores entre faixas. Evitar trabalho contínuo quando a imagem estiver estática.

## 6. Letras, romanização e chaves pessoais

Permitir ativar cada provedor, escolher a fonte preferida e autorizar ou desativar alternativas. Mostrar o provedor em uso e a precisão disponível. Explicar quais metadados serão enviados antes de habilitar consultas externas. Não enviar áudio.

| Provedor estudado | Avaliação inicial |
|---|---|
| [LRCLIB](https://lrclib.net/docs) | Candidato para texto simples e sincronização por linha. Verificar limites de uso. |
| [Unison](https://lyrics-api-docs.boidu.dev/unison) | Conteúdo comunitário. Prever créditos ao serviço e ao colaborador e revisar elegibilidade do projeto. |
| [lrc.red](https://lrc.red/api), antigo BiniLyrics | Verificar formatos disponíveis, identificar o aplicativo e incluir atribuição conforme os termos. |
| [Better Lyrics](https://lyrics-api-docs.boidu.dev/docs/authentication) | Avaliar sincronização detalhada e limitações de acesso para faixas ausentes do cache. |
| [QQ Music e KuGou](https://lyrics-api-docs.boidu.dev/docs/providers) | Alternativas documentadas pelo Better Lyrics. Avaliar cobertura e permissões separadamente. |
| NetEase Cloud Music e YouTube Music | Adiar até confirmar uma integração pública autorizada e adequada ao projeto. |

“Timed from the original” permanece como recurso a investigar. Os prints não confirmam um provedor independente com esse nome.

**Chave do usuário.** Quando o provedor permitir credenciais próprias, oferecer um campo mascarado por serviço e ações para testar, substituir e apagar. Diferenciar chave inválida, limite atingido, indisponibilidade e ausência de resultado. Não embutir segredos do desenvolvedor no executável.

- No modo totalmente portátil, manter a chave somente em memória por padrão e solicitar novamente ao reiniciar.
- Oferecer como opção o Gerenciador de Credenciais do Windows, explicando que a chave fica vinculada ao usuário naquele computador e não acompanha a pasta.
- Excluir segredos de arquivos de configuração, presets, registros e diagnósticos. Uma chave autentica o acesso ao serviço e não concede automaticamente direitos sobre o conteúdo.

**Apresentação.** Para conteúdo autorizado, criar uma animação própria inspirada na experiência do Apple Music, com linha ativa em foco, movimento vertical suave e linhas adjacentes progressivamente atenuadas. Respeitar a precisão real fornecida por sílaba, palavra ou linha. Texto sem marcação temporal terá leitura estática ou rolagem manual.

**Romanização.** Oferecer original, romanização ou ambos, com tipografia independente. Começar por japonês (Hepburn), mandarim (pinyin com tons opcionais) e coreano (Romanização Revisada). Preferir leituras fornecidas e autorizadas. Avaliar dicionários locais sob demanda para transformações permitidas, verificando licença, tamanho, consumo e leituras ambíguas.

Antes de habilitar cada integração pública, documentar termos da API, direitos de exibição e transformação, atribuição e condições de cache. Não distribuir um catálogo de letras junto ao programa.

## 7. Arquitetura técnica

Organizar o código em um Cargo Workspace. Começar com um processo residente que compartilha serviços e cria a interface de configuração sob demanda. Medir a memória liberada ao fechar o editor antes de decidir sobre outro processo.

| Módulo | Responsabilidade |
|---|---|
| `platform` | Win32 e windows-rs, janelas, DWM, desktop, barra, monitores e bandeja. |
| `media` | Sessões GSMTC, metadados, capa, posição e controles suportados. |
| `audio` | WASAPI Process Loopback, análise local por processo e processos filhos, sem gravar áudio. |
| `spectrum` | FFT, bandas logarítmicas, suavização e buffers reutilizáveis. |
| `widgets` | Instâncias, associação entre sessões e processos, estados e compartilhamento de recursos. |
| `render` | Direct2D, DirectWrite, DirectComposition e, se necessário, Direct3D 11 e DXGI. |
| `editor` | Configurações, prévia, layout, histórico e acessibilidade. |
| `lyrics` | Provedores opcionais, atribuição, permissões e módulos linguísticos. |
| `storage` | Configuração versionada, migração, temas, cache limitado e acesso seguro às credenciais. |

**Risco importante.** A sessão de mídia identifica o aplicativo e a captura usa processos. Validar a associação com Spotify, players locais e processos auxiliares. Não substituir silenciosamente uma fonte filtrada pelo áudio geral do sistema. O isolamento de abas do navegador fica fora da garantia inicial.

Compartilhar captura, metadados, textura da capa e análise compatível por fonte. Separar o desenho da superfície de destino para permitir uma futura saída visual para OBS, sem implementar essa integração agora.

## 8. Fluidez, consumo e testes

- **Memória.** Mirar até 150 MB em uso cotidiano e adotar 300 MB como orçamento máximo do conjunto de processos do Sonivitra. São metas a medir. Registrar memória privada residente, pico e memória de GPU separadamente.
- **FPS por widget.** Priorizar 30 e 60, com 60 como padrão. Incluir 120, 144, 165, 180, 240 e a frequência atual do monitor. Ajustar a lista à tela de destino. O modo automático acompanha mudanças de monitor.
- **Economia opcional.** Detectar tela cheia exclusiva e janela sem bordas cobrindo o monitor. Oferecer pausa no monitor ocupado, pausa global ou nenhuma pausa. Suspender apenas o trabalho visual e a análise sem consumidores, sem pausar o player.
- **Retomada.** Atualizar o estado atual antes de voltar a desenhar. Não reproduzir animações acumuladas durante a suspensão.

### Matriz mínima de validação

| Cenário | Evidência esperada |
|---|---|
| Spotify e player local simultâneos | Cada widget mostra os dados e o espectro da fonte escolhida. Sons de outros aplicativos não interferem. |
| Quatro widgets, duas fontes e editor aberto | Sem quinta instância. Capturas compartilhadas, memória e tempos de quadro registrados. |
| Monitor de 240 Hz e outro de 60 Hz | FPS por tela, mudança de monitor e pausa seletiva funcionando. Medir em hardware disponível e declarar o que não foi testado. |
| Sessão prolongada e trocas repetidas de faixa | Memória estabilizada, sem crescimento contínuo de texturas, janelas ou identificadores. |
| Rede offline, chave inválida e provedor indisponível | Espectro e metadados locais continuam funcionando. Nenhuma credencial aparece no diagnóstico. |
| ZIP em outro computador | Preferências preservadas, monitores remapeados, fontes ausentes identificadas e credenciais locais solicitadas novamente. |

Medir em compilação de distribuição. Registrar versão do Windows, CPU, GPU, resolução, DPI, efeitos ativos, quadros perdidos e tempos de quadro. Se o orçamento for excedido, revisar caches, superfícies e dicionários antes de reduzir qualidade visual.

## 9. Sequência de desenvolvimento

- [ ] **M0 — Viabilidade.** Provar `Win + D`, recuperação do Explorer, seleção Spotify versus player local e os três cenários da barra. Registrar limitações por versão do Windows.
- [ ] **M1 — Primeiro widget.** Entregar um desktop funcional com capa, metadados, espectro, troca de faixa, desaparecimento e retorno da fonte.
- [ ] **M2 — Múltiplas instâncias.** Implementar quatro vagas, filtros, compartilhamento, persistência, vários monitores e pausa inteligente.
- [ ] **M3 — Experiência visual.** Incorporar a identidade oficial v3 e validar a leitura do ícone em 16, 24, 32 e 48 px nos temas claro e escuro. Construir a central Fluent, presets, editor avançado, paletas dinâmicas e opções de FPS. Validar acessibilidade e fluidez.
- [ ] **M4 — Barra de tarefas.** Finalizar as modalidades aprovadas em M0. Testar coexistência, colisões e recuperação. Decidir o que entra na primeira versão.
- [ ] **M5 — Letras opcionais.** Validar provedores, permissões e atribuições. Implementar credenciais próprias quando suportadas e testar a experiência visual e os idiomas com conteúdo autorizado.
- [ ] **M6 — Publicação.** Executar a matriz de testes, verificar portabilidade em Windows limpo, revisar licenças das dependências e publicar código, ZIP, documentação e limitações conhecidas.

**Primeiro resultado esperado.** Uma demonstração técnica com Spotify e um player local, dois widgets independentes, persistência com `Win + D` e evidência de como a barra reage ao abrir novos aplicativos. Essa demonstração orientará o editor e reduzirá o risco de redesenhar a integração depois.

## 10. Decisões ainda abertas

- Definir a versão mínima do Windows 11 e as arquiteturas de CPU suportadas após M0.
- Escolher entre `GPL-3.0-only` e `GPL-3.0-or-later` antes de publicar o repositório.
- Confirmar quais provedores e dicionários atendem às exigências de uso gratuito, atribuição e distribuição.
- Registrar quais versões do Windows permitem reserva real de espaço sem depender de programas externos.

## Referências técnicas

- [Rust para Windows](https://github.com/microsoft/windows-rs) e [DirectComposition](https://learn.microsoft.com/en-us/windows/win32/directcomp/directcomposition-portal).
- [Materiais do Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/materials) e [tipos de fundo do DWM](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type).
- [Captura por processo](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/) e [sessões de mídia do Windows](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssession).
- [Barra de tarefas](https://learn.microsoft.com/en-us/windows/win32/shell/taskbar) e [comportamento das AppBars](https://learn.microsoft.com/en-us/windows/win32/shell/application-desktop-toolbars).
