# Especificação — Visiomat v5 (M20 Cores, M21–M23 Estilo)

Delta sobre a v4. O que não está aqui continua valendo.

## 1. O que muda
- Paletas de cores para a tela inteira (cena, aulas do Por quê? e interface): quatro prontas e as do usuário,
  criadas com qualquer cor, salvas entre sessões, renomeadas e apagadas.
- Na interface o nome é **Cores** (paleta), para não confundir com os temas do Por quê?. No código: `Palette`.
- É assunto só do front: o Rust não muda.

## 2. Paletas
- Uma paleta tem nome, oito cores principais e, opcionalmente, ajustes nas outras:
  - principais: Fundo, Painéis, Célula, Contorno, Texto, Destaque (célula escolhida e botões ativos), Positivo e
    Negativo;
  - as outras (Botões, Linhas, Texto apagado, Fundo da balança, Contorno de grupo, Célula candidata, Rótulo,
    Etiqueta do resultado, Certo, Aviso, Erro e os cinco tons das aulas) saem das principais por mistura; cada
    uma pode ser fixada à mão e voltar a ser automática.
- Prontas: **Escura** (a de sempre), **Clara**, **Lousa** (verde de quadro-negro) e **Papel** (creme, tinta
  marrom). Não se editam; em todas, positivo (azul) e negativo (vermelho) ficam bem distintos.
- Branco e preto dos glóbulos (brilho, laço, letra da caixa) não mudam: ficam sobre o azul ou o vermelho.
- Números nas células da aula: cor do texto, ou o mais escuro entre texto e fundo nos tons claros (`b`, `b2`,
  `both`); se o contraste com o tom ficar abaixo de 2, a outra.

## 3. Aplicar
- A paleta à vista (a em edição, ou a escolhida) vira as cores do canvas (`theme`) e as variáveis CSS (`--bg`,
  `--panel`, `--text`, `--accent`, `--pos`, `--neg`…) da raiz do documento.
- A cena redesenha sem perder nada: texturas dos glóbulos e vistas refeitas, câmera, seleção e isolamento
  intactos. Durante a reação do `=`, só o fundo muda na hora; o resto espera o fim. A reexecução da célula
  aberta para. A aula mostra a
  etapa à vista pronta, já nas cores novas.

## 4. Onde fica
- Botão **Cores** na barra de status, à direita, nos cinco módulos. Abre um painel flutuante acima dela, sem cobrir
  a cena inteira (a prévia é a própria tela).
- Lista: cada paleta com cinco amostras (fundo, célula, positivo, negativo, destaque) e o nome; clicar usa. Em
  cada uma, **Duplicar**; nas do usuário também **Editar** e **Apagar** (o segundo clique confirma).
- Editor (de uma cópia nova ou de uma do usuário): Nome, as oito principais e **Mais cores** recolhido, com ↺
  nas fixadas à mão. Cada mudança aparece na hora. Aviso quando positivo e negativo ficam parecidos demais
  (distância "redmean" abaixo de 250; as prontas ficam acima de 330). **Salvar** guarda e passa a usar;
  **Cancelar** e ✕ voltam à anterior.
- Persistência no localStorage: `visiomat.palette` (a escolhida) e `visiomat.palettes` (as do usuário, em JSON).
  Entradas inválidas são ignoradas ao carregar.

## 5. Estilo (M21)
- O desenho dos objetos da cena, independente das cores: **Clássico** (o de sempre: pontos, pizzas, caixas de
  presente), **Microscópio** e **Caixas** (§6). No código: `style` (`src/lib/canvas/style.ts`), lido na hora de desenhar, como
  `theme`. Só front: o Rust não muda.
- O estilo muda só o desenho de cada coisa. Tamanhos, posições, áreas de clique, rótulos, a balança e todas as
  animações são os mesmos. Positivo é sempre azul e negativo vermelho (o tom vem da paleta). As aulas do Por quê?
  não mudam: os desenhos delas precisam de retângulos e faixas exatos.
- Microscópio:
  - célula: cantos mais redondos e uma faixa translúcida por dentro do contorno (membrana dupla); o contorno
    (e o destaque de escolhida ou candidata) é o de sempre; o grupo continua tracejado;
  - membrana viva: a célula parada respira (corpo ±1,2 %, ciclo de 4 s, fase por célula); só o corpo, nunca os
    glóbulos; parada durante a reação do `=` e com movimento reduzido pedido no sistema;
  - glóbulo: organela com borda clara, núcleo escuro e brilho, no mesmo raio do ponto;
  - fração: o mesmo gomo da pizza, com citoplasma mais escuro por dentro e borda clara;
  - caixa: vesícula de cantos redondos; uma parede a mais por grau acima de 1 (até 3) só na fechada; a tampa é
    a calota de cima, separada por uma costura, e é ela que se rompe e sobe ao abrir; de longe, cápsula lisa
    com a letra (`x` ou `?`);
  - fundo: textura fina parada e vinheta suave (até ~25 % mais escuro nos cantos), fixas na tela.
- Botão **Estilo** na barra de status, ao lado de **Cores** (um painel aberto por vez): dois cartões com
  miniatura; clicar aplica na hora, pelo mesmo caminho da troca de paleta (§3). Lembrado em `visiomat.style`.

## 6. Estilo Caixas (M22)
- Número é caixa aberta; incógnita é caixa fechada. A unidade continua ponto e a fração continua pizza: o 1 não
  vira caixa, senão número e incógnita se confundem.
- Célula: caixa de papelão aberta, nas cores da célula; por dentro, a parede do fundo numa faixa no alto (cabe
  no espaço livre de 14 px acima dos itens); por fora, as duas abas de cima abertas para os lados, baixas (7 px).
  A mãe montada é a mesma caixa, tracejada.
- Caixa `x` (ou `?`): caixa de papelão fechada, na cor do sinal; cantos retos, tampa com a emenda das abas e a
  fita no meio, faixas de grau na lateral e o expoente, sem laço. Ao abrir, a tampa sobe como no Clássico; `x²`
  abre em caixas `x` (caixa de caixas), como o motor já faz.
- Sem respiração e sem fundo próprio (são do Microscópio).
- A partir do M23 o desenho do Microscópio e das Caixas é o de §7; o texto acima vale para o que §7 não muda.

## 7. Arte sob medida (M23)
- Microscópio e Caixas ganham arte própria, desenhada para cores fixas. **Cores só vale no Clássico**: nos
  outros dois o botão fica apagado (dica: "As cores só mudam no estilo Clássico; os outros têm cores
  próprias") e a interface usa a paleta do estilo (`STYLE_PALETTES`). A paleta escolhida continua guardada e
  volta ao retornar ao Clássico.
- Posições, tamanhos, áreas de clique, rótulos e animações continuam os mesmos.
- Peças fixas (glóbulo, fatias de 1/2 a 1/24, caixas de grau 1 a 3 inteira, corpo, tampa e aberta) são SVGs
  gerados no front e rasterizados em texturas quando o estilo é escolhido (`src/lib/canvas/skin.ts`); até
  ficarem prontas, e para fatias menores que 1/24, vale o desenho do Clássico. Letra e expoente vão por cima,
  como texto. A prévia aprovada está em `docs/previa-estilos.html`.
- Células são vetoriais (mudam de tamanho a cada quadro da reação).
- Microscópio:
  - lâmina clara com manchas e muita sujeira (detritos, bolhas, fibras), fixa na tela;
  - célula de contorno irregular (formato fixo por célula, que acompanha o tamanho sem saltar), halo claro,
    citoplasma manchado, retículo e grânulos;
  - glóbulo: organela irregular (quatro moldes, escolhidos pelo glóbulo);
  - fração: gomo irregular que ainda vale o mesmo que os outros;
  - caixa: vesícula irregular; aberta, a boca rasgada no alto.
- Caixas:
  - mesa de madeira;
  - célula: caixa de papelão aberta com sombra, abas e fundo; a mãe montada é uma bandeja rasa com o
    tracejado a lápis no fundo;
  - glóbulo: bolinha de gude; fração: peça de pizza de madeira pintada;
  - caixa `x`: caixa pintada com fita e etiqueta.
- Grupos da reação, no Microscópio e nas Caixas, usam a célula tracejada do estilo.
