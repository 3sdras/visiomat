#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(2)
= Produtos notáveis #text(size: 0.6em)[(ou não!)]

Desenvolva os produtos. Se a expressão já estiver desenvolvida, fatore-a quando for um trinômio quadrado perfeito (TQP) ou uma diferença de quadrados; se não for, diga que não é.

#colunas(quantidade: 4, espacamento: 0.4cm)[
  #set text(size: 8pt)
  #set par(leading: 2em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $(x+2)^2$
  + $(x+5)^2$
  + $(a+3)^2$
  + $(m+n)^2$
  + $(2x+1)^2$
  + $(3a+b)^2$
  + $(x-2)^2$
  + $(a-4)^2$
  + $(p-q)^2$
  + $(2x-3)^2$
  + $(x+3)(x-3)$
  + $(a+5)(a-5)$
  + $(2x+y)(2x-y)$
  + $(3m+2n)(3m-2n)$
  + $(x+1)^2$
  + $(y-1)^2$
  + $(a+b)(a-b)$
  + $(4x+z)(4x-z)$
  + $(x+2y)^2$
  + $(x-2y)^2$
  + $(2a+3b)^2$
  + $(2a-3b)^2$
  + $(3x+y)(3x-y)$
  + $(m+3n)^2$
  + $(m-3n)^2$
  + $(5p+q)(5p-q)$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $(x+7)^2$
  + $(x-7)^2$
  + $(2a+b)^2$
  + $(2a-b)^2$
  + $(3x+2)^2$
  + $(3x-2)^2$
  + $(4m+n)^2$
  + $(4m-n)^2$
  + $(x+y)(x-y)$
  + $(2a+5b)(2a-5b)$
  + $(3p+q)(3p-q)$
  + $(a+2b)^2$
  + $(a-2b)^2$
  + $(2x+3y)(2x-3y)$
  + $(5m+n)^2$
  + $(5m-n)^2$
  + $(x+4y)^2$
  + $(x-4y)^2$
  + $(2p+q)^2$
  + $(2p-q)^2$
  + $(6x+y)(6x-y)$
  + $(a+b)^2$
  + $(a-b)^2$
  + $(2m+3n)^2$
  + $(2m-3n)^2$
  + $(4a+3b)(4a-3b)$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $x^2+6x+9$
  + $x^2-10x+25$
  + $4x^2+12x+9$
  + $9a^2-12a b+4b^2$
  + $x^2+4x+5$
  + $a^2-6a+8$
  + $-(x+2)^2$
  + $(-x+3)^2$
  + $(-x-3)^2$
  + $(2x+3)(2x-3)$
  + $(x+y)^2-(x-y)^2$
  + $(a+b)^2+(a-b)^2$
  + $(x+2)^2-(x^2+4x+4)$
  + $(x+3)(x-3)+9$
  + $x^2+2x y+y^2$
  + $x^2-2x y+y^2$
  + $4a^2-9b^2$
  + $9m^2+12m n+4n^2$
  + $x^2+9$
  + $(x-1)^2$
  + $(3-x)^2$
  + $x^2-9$
  + $(x-y)(y+x)$
  + $(a+2b)^2-(a-2b)^2$
  + $(x+y)^2+(x-y)^2-2x^2$
  + $x^2+2x+1$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $(x+2)^2+(x-2)^2$
  + $(x+3)^2-(x-3)^2$
  + $(2x+1)^2-(2x-1)^2$
  + $(a+b)^2-(a-b)^2$
  + $(x+1)(x-1)(x^2+1)$
  + $(3x+2)^2-(3x-2)^2$
  + $(2a+3b)^2+(2a-3b)^2$
  + $(a+b+c)^2$
  + $(x+2)(x-2)+(x+2)^2$
  + $(a+b)(a-b)+(a-b)^2$
  + $(x+1)(x-1)+(x-1)^2$
  + $(2x+3)^2-(2x+3)(2x-3)$
  + $(x+y)^2-(x^2+y^2)$
  + $(2a-b)^2-(4a^2+b^2)$
  + $(x+3)^2-x(x+6)$
  + $(x-4)^2-x(x-8)$
  + $(a+b)^2-4a b$
  + $(x+y)^2-(x+y)(x-y)$
  + $(x-3)^2-(3-x)^2$
  + $(x+y)(x-y)+(x+y)^2$
  + $(2x+3y)^2-(2x-3y)^2$
  + $(x^2+3)^2$
  + $16x^2-24x y+9y^2$
  + $25a^2+20a b+4b^2$
  + $x^2-14x+49$
  + $4m^2-12m n+9n^2$
]
