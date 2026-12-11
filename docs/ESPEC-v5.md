# Especificação — Visiomat v5 (M20, Cores)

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
