#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(3)
= Gabarito

_Componentes_

#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 7pt)
  #set par(leading: 0.7em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $(8,0)$
  + $(0,10)$
  + $(6sqrt(3),6)$
  + $(6,6sqrt(3))$
  + $(5sqrt(2),5sqrt(2))$
  + $5$
  + $13$
  + $17$
  + $5$
  + $10$
  + $12$
  + $12$
  + $(7,7sqrt(2))$
  + $0$
  + $0$
  + $destaque(sqrt(3)/3)$
  + $1$
  + $sqrt(3)$
  + $(7sqrt(3),7)$
  + $(7,7sqrt(3))$
  + $(6,6)$
  + $(destaque(3/5),destaque(4/5))$
  + $(13,destaque(5/12))$
  + $(4sqrt(2),45°)$
  + $(10,30°)$
  + $(10,60°)$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $(20,0)$
  + $(0,20)$
  + $(9sqrt(3),9)$
  + $(9,9sqrt(3))$
  + $(8,8)$
  + $13$
  + $17$
  + $25$
  + $15$
  + $(4sqrt(3),8)$
  + $(5sqrt(3),10)$
  + $(12,12)$
  + $(2,60°)$
  + $(2,30°)$
  + $11$
  + $45°$
  + $30°$
  + $60°$
  + $(8sqrt(3),8)$
  + $(8,8sqrt(3))$
  + $20$
  + $29$
  + $13$
  + $10$
  + $6$
  + $(2sqrt(3),6)$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $(9,0)$
  + $(0,9)$
  + $(3sqrt(3),3)$
  + $(3,3sqrt(3))$
  + $30°$
  + $60°$
  + $5sqrt(2)$
  + $destaque(4/3)$
  + $7$
  + $7$
  + $4$
  + $5$
  + $(4sqrt(3),8sqrt(3))$
  + $(4sqrt(3),8sqrt(3))$
  + $(9,9sqrt(2))$
  + $(8sqrt(2),1)$
  + $30°$
  + $60°$
  + não; $(5sqrt(3),5)$
  + não; $(5,5sqrt(3))$
  + $2sqrt(2)$
  + $12$
  + $12$
  + $(6,2sqrt(3))$
  + $(12,8sqrt(3))$
  + $0$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $(5sqrt(3),5)$
  + $(12,30°)$
  + $(17,destaque(15/8))$
  + $(10sqrt(2),10sqrt(2))$
  + $(10,10sqrt(3))$
  + $13$; 2º quadrante
  + $13$; 4º quadrante
  + $17$
  + $5sqrt(3)-5$
  + $0$
  + $destaque(7/5)$
  + $destaque(-7/13)$
  + $(9,18)$
  + $(9,18)$
  + $(5sqrt(2),10)$
  + $(25,destaque(24/7))$
  + $(25,destaque(7/24))$
  + $24$
  + $24$
  + $destaque(15(sqrt(3)+1)/2)$
  + $destaque(15(sqrt(3)+1)/2)$
  + $144$
  + $(destaque(3/5),destaque(4/5))$
  + $(destaque(5/13),destaque(12/13))$
  + $destaque(21/20)$
  + $(0,0)$
]
