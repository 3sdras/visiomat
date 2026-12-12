#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(3)
= Componentes

Para um vetor $bold(v)$ de módulo $|bold(v)|$ e ângulo $theta$ medido a partir do eixo $x$ positivo, use $v_x=|bold(v)| cos theta$, $v_y=|bold(v)| sin theta$ e $tan theta=destaque(v_y/v_x)$. Dê respostas exatas.

#[
  #set text(size: 7pt)
  #set par(leading: 0.88em)

  #let diagnostico = [

  *Diagnóstico*

  #block(width: 100%)[
    #table(
      columns: (0.45cm, 1fr, 1fr, 1fr),
      align: center,
      stroke: .4pt,
      inset: 1.5pt,
      table.header([$theta$], [$sin theta$], [$cos theta$], [$tan theta$]),
      [$0°$], [$0$], [$1$], [$0$],
      [$30°$], [$1 slash 2$], [$sqrt(3) slash 2$], [$sqrt(3) slash 3$],
      [$45°$], [$sqrt(2) slash 2$], [$sqrt(2) slash 2$], [$1$],
      [$60°$], [$sqrt(3) slash 2$], [$1 slash 2$], [$sqrt(3)$],
      [$90°$], [$1$], [$0$], [$∄$],
    )
  ]

  #set enum(numbering: "a)", tight: true)
  + $|bold(v)|=8$, $theta=0°$: determine $(v_x,v_y)$.
  + $|bold(v)|=10$, $theta=90°$: determine $(v_x,v_y)$.
  + $|bold(v)|=12$, $theta=30°$: determine $(v_x,v_y)$.
  + $|bold(v)|=12$, $theta=60°$: determine $(v_x,v_y)$.
  + $|bold(v)|=10$, $theta=45°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(3,4)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(5,12)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(8,15)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(-3,4)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(6,-8)$: determine $|bold(v)|$.
  + $theta=30°$, $v_x=6sqrt(3)$: determine $|bold(v)|$.
  + $theta=60°$, $v_y=6sqrt(3)$: determine $|bold(v)|$.
  + $theta=45°$, $v_x=7$: determine $(v_y,|bold(v)|)$.
  + $theta=0°$, $|bold(v)|=9$: determine $v_y$.
  + $theta=90°$, $|bold(v)|=9$: determine $v_x$.
  + Determine $tan 30°$.
  + Determine $tan 45°$.
  + Determine $tan 60°$.
  + $|bold(v)|=14$, $theta=30°$: determine $(v_x,v_y)$.
  + $|bold(v)|=14$, $theta=60°$: determine $(v_x,v_y)$.
  + $|bold(v)|=6sqrt(2)$, $theta=45°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(9,12)$: determine $(cos theta,sin theta)$.
  + $(v_x,v_y)=(12,5)$: determine $(|bold(v)|,tan theta)$.
  + $v_x=v_y=4$: determine $(|bold(v)|,theta)$.
  + $(v_x,v_y)=(5sqrt(3),5)$: determine $(|bold(v)|,theta)$.
  + $(v_x,v_y)=(5,5sqrt(3))$: determine $(|bold(v)|,theta)$.

  ]

  #let fixacao = [

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $|bold(v)|=20$, $theta=0°$: determine $(v_x,v_y)$.
  + $|bold(v)|=20$, $theta=90°$: determine $(v_x,v_y)$.
  + $|bold(v)|=18$, $theta=30°$: determine $(v_x,v_y)$.
  + $|bold(v)|=18$, $theta=60°$: determine $(v_x,v_y)$.
  + $|bold(v)|=8sqrt(2)$, $theta=45°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(-5,12)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(-8,15)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(7,-24)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(-9,-12)$: determine $|bold(v)|$.
  + $theta=30°$, $v_y=4$: determine $(v_x,|bold(v)|)$.
  + $theta=60°$, $v_x=5$: determine $(v_y,|bold(v)|)$.
  + $theta=45°$, $|bold(v)|=12sqrt(2)$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(1,sqrt(3))$: determine $(|bold(v)|,theta)$.
  + $(v_x,v_y)=(sqrt(3),1)$: determine $(|bold(v)|,theta)$.
  + $(v_x,v_y)=(0,-11)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(7,7)$: determine $theta$.
  + $(v_x,v_y)=(2sqrt(3),2)$: determine $theta$.
  + $(v_x,v_y)=(4,4sqrt(3))$: determine $theta$.
  + $|bold(v)|=16$, $theta=30°$: determine $(v_x,v_y)$.
  + $|bold(v)|=16$, $theta=60°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(12,16)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(20,21)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(5,-12)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(-6,8)$: determine $|bold(v)|$.
  + $theta=45°$, $(v_x,v_y)=(3sqrt(2),3sqrt(2))$: determine $|bold(v)|$.
  + $theta=60°$, $|bold(v)|=4sqrt(3)$: determine $(v_x,v_y)$.

  ]

  #let atencao = [

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $|bold(v)|=9$, $theta=0°$: determine $(v_x,v_y)$.
  + $|bold(v)|=9$, $theta=90°$: determine $(v_x,v_y)$.
  + $|bold(v)|=6$, $theta=30°$: determine $(v_x,v_y)$.
  + $|bold(v)|=6$, $theta=60°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(5sqrt(3),5)$: determine $theta$.
  + $(v_x,v_y)=(5,5sqrt(3))$: determine $theta$.
  + $|bold(v)|=10$, $v_y=5sqrt(2)$: determine $v_x>0$.
  + $(v_x,v_y)=(6,8)$: determine $tan theta$.
  + $(v_x,v_y)=(0,-7)$: determine $|bold(v)|$.
  + $(v_x,v_y)=(-7,0)$: determine $|bold(v)|$.
  + $|bold(v)|=5$, $v_x=-3$: determine $v_y>0$.
  + $(v_x,v_y)=(3,-4)$: determine $|bold(v)|$.
  + $theta=30°$, $v_x=12$: determine $(v_y,|bold(v)|)$.
  + $theta=60°$, $v_y=12$: determine $(v_x,|bold(v)|)$.
  + $theta=45°$, $v_y=9$: determine $(v_x,|bold(v)|)$.
  + $(v_x,v_y)=(8,8)$: determine $(|bold(v)|,tan theta)$.
  + $(v_x,v_y)=(6sqrt(3),6)$: determine $theta$.
  + $(v_x,v_y)=(6,6sqrt(3))$: determine $theta$.
  + $theta=30°$, $|bold(v)|=10$, $(v_x,v_y)=(5,5sqrt(3))$: correto?
  + $theta=60°$, $|bold(v)|=10$, $(v_x,v_y)=(5sqrt(3),5)$: correto?
  + $(v_x,v_y)=(2,2)$: determine $|bold(v)|$.
  + $|bold(v)|=13$, $v_x=5$: determine $v_y>0$.
  + $|bold(v)|=13$, $v_y=5$: determine $v_x>0$.
  + $theta=30°$, $|bold(v)|=4sqrt(3)$: determine $(v_x,v_y)$.
  + $theta=60°$, $v_x=4sqrt(3)$: determine $(v_y,|bold(v)|)$.
  + $(v_x,v_y)=(0,0)$: determine $|bold(v)|$.

  ]

  #let avaliacao = [

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $|bold(v)|=10$, $theta=30°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(6sqrt(3),6)$: determine $(|bold(v)|,theta)$.
  + $(v_x,v_y)=(8,15)$: determine $(|bold(v)|,tan theta)$.
  + $|bold(v)|=20$, $theta=45°$: determine $(v_x,v_y)$.
  + $|bold(v)|=20$, $theta=60°$: determine $(v_x,v_y)$.
  + $(v_x,v_y)=(-5,12)$: determine $|bold(v)|$ e o quadrante.
  + $(v_x,v_y)=(12,-5)$: determine $|bold(v)|$ e o quadrante.
  + $(v_x,v_y)=(-8,-15)$: determine $|bold(v)|$.
  + $|bold(v)|=10$, $theta=30°$: determine $v_x-v_y$.
  + $|bold(v)|=10$, $theta=45°$: determine $v_x-v_y$.
  + $(v_x,v_y)=(9,12)$: determine $cos theta+sin theta$.
  + $(v_x,v_y)=(5,12)$: determine $cos theta-sin theta$.
  + $theta=30°$, $v_x=9sqrt(3)$: determine $(v_y,|bold(v)|)$.
  + $theta=60°$, $v_y=9sqrt(3)$: determine $(v_x,|bold(v)|)$.
  + $theta=45°$, $v_x=5sqrt(2)$: determine $(v_y,|bold(v)|)$.
  + $(v_x,v_y)=(7,24)$: determine $(|bold(v)|,tan theta)$.
  + $(v_x,v_y)=(24,7)$: determine $(|bold(v)|,tan theta)$.
  + $|bold(v)|=26$, $v_x=10$: determine $v_y>0$.
  + $|bold(v)|=25$, $v_y=7$: determine $v_x>0$.
  + $|bold(v)|=15$, $theta=30°$: determine $v_x+v_y$.
  + $|bold(v)|=15$, $theta=60°$: determine $v_x+v_y$.
  + $|bold(v)|=12sqrt(2)$, $theta=45°$: determine $v_x dot v_y$.
  + $(v_x,v_y)=(3,4)$: determine $cos theta$ e $sin theta$.
  + $(v_x,v_y)=(5,12)$: determine $cos theta$ e $sin theta$.
  + $(v_x,v_y)=(20,21)$: determine $tan theta$.
  + $|bold(v)|=0$: determine $(v_x,v_y)$.
  ]

  #grid(
    columns: (1.35fr, 1fr, 1fr, 1fr),
    gutter: 0.5cm,
    diagnostico,
    fixacao,
    atencao,
    avaliacao,
  )
]
