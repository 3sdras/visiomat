#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(2)
= Gabarito

_Produtos notáveis_

#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 8pt)
  #set par(leading: 1em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $x^2+4x+4$
  + $x^2+10x+25$
  + $a^2+6a+9$
  + $m^2+2m n+n^2$
  + $4x^2+4x+1$
  + $9a^2+6a b+b^2$
  + $x^2-4x+4$
  + $a^2-8a+16$
  + $p^2-2p q+q^2$
  + $4x^2-12x+9$
  + $x^2-9$
  + $a^2-25$
  + $4x^2-y^2$
  + $9m^2-4n^2$
  + $x^2+2x+1$
  + $y^2-2y+1$
  + $a^2-b^2$
  + $16x^2-z^2$
  + $x^2+4x y+4y^2$
  + $x^2-4x y+4y^2$
  + $4a^2+12a b+9b^2$
  + $4a^2-12a b+9b^2$
  + $9x^2-y^2$
  + $m^2+6m n+9n^2$
  + $m^2-6m n+9n^2$
  + $25p^2-q^2$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $x^2+14x+49$
  + $x^2-14x+49$
  + $4a^2+4a b+b^2$
  + $4a^2-4a b+b^2$
  + $9x^2+12x+4$
  + $9x^2-12x+4$
  + $16m^2+8m n+n^2$
  + $16m^2-8m n+n^2$
  + $x^2-y^2$
  + $4a^2-25b^2$
  + $9p^2-q^2$
  + $a^2+4a b+4b^2$
  + $a^2-4a b+4b^2$
  + $4x^2-9y^2$
  + $25m^2+10m n+n^2$
  + $25m^2-10m n+n^2$
  + $x^2+8x y+16y^2$
  + $x^2-8x y+16y^2$
  + $4p^2+4p q+q^2$
  + $4p^2-4p q+q^2$
  + $36x^2-y^2$
  + $a^2+2a b+b^2$
  + $a^2-2a b+b^2$
  + $4m^2+12m n+9n^2$
  + $4m^2-12m n+9n^2$
  + $16a^2-9b^2$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $(x+3)^2$
  + $(x-5)^2$
  + $(2x+3)^2$
  + $(3a-2b)^2$
  + não é TQP
  + não é TQP
  + $-x^2-4x-4$
  + $x^2-6x+9$
  + $x^2+6x+9$
  + $4x^2-9$
  + $4x y$
  + $2a^2+2b^2$
  + $0$
  + $x^2$
  + $(x+y)^2$
  + $(x-y)^2$
  + $(2a+3b)(2a-3b)$
  + $(3m+2n)^2$
  + não é TQP
  + $x^2-2x+1$
  + $x^2-6x+9$
  + $(x+3)(x-3)$
  + $x^2-y^2$
  + $8a b$
  + $2y^2$
  + $(x+1)^2$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $2x^2+8$
  + $12x$
  + $8x$
  + $4a b$
  + $x^4-1$
  + $24x$
  + $8a^2+18b^2$
  + $a^2+b^2+c^2+2a b+2a c+2b c$
  + $2x^2+4x$
  + $2a^2-2a b$
  + $2x^2-2x$
  + $12x+18$
  + $2x y$
  + $-4a b$
  + $9$
  + $16$
  + $a^2-2a b+b^2 = (a-b)^2$
  + $2x y+2y^2$
  + $0$
  + $2x^2+2x y$
  + $24x y$
  + $x^4+6x^2+9$
  + $(4x-3y)^2$
  + $(5a+2b)^2$
  + $(x-7)^2$
  + $(2m-3n)^2$
]
