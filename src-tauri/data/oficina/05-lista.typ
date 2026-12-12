#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(4)
= Expoentes negativos e fracionários

Simplifique cada expressão. Onde houver letras, considere-as positivas e diferentes de zero, salvo indicação contrária.

#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 7pt)
  #set par(leading: 1.5em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $2^(-1)$
  + $3^(-2)$
  + $10^(-3)$
  + $x^(-1)$
  + $a^(-3)$
  + $(2x)^(-1)$
  + $(3a)^(-2)$
  + $x^2 dot x^(-5)$
  + $a^4 slash a^7$
  + $(x^3)^(-2)$
  + $4^(1 slash 2)$
  + $9^(1 slash 2)$
  + $8^(1 slash 3)$
  + $27^(1 slash 3)$
  + $16^(3 slash 2)$
  + $8^(2 slash 3)$
  + $x^(1 slash 2)$
  + $x^(1 slash 3)$
  + $a^(3 slash 2)$
  + $b^(4 slash 3)$
  + $sqrt(25x^2)$
  + $root(3, 8a^3)$
  + $x^(-1 slash 2)$
  + $y^(-2 slash 3)$
  + $(a^(1 slash 2))^2$
  + $(m^(1 slash 3))^3$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $5^(-1)$
  + $(x^2)^(-1)$
  + $a^(-2) dot a^5$
  + $m^(-3) slash m^(-1)$
  + $(2x)^(-2)$
  + $(a slash b)^(-1)$
  + $16^(-1 slash 2)$
  + $27^(-1 slash 3)$
  + $81^(1 slash 2)$
  + $125^(1 slash 3)$
  + $81^(3 slash 2)$
  + $27^(2 slash 3)$
  + $x^(2 slash 2)$
  + $a^(6 slash 3)$
  + $b^(3 slash 2) dot b^(1 slash 2)$
  + $c^(5 slash 3) slash c^(2 slash 3)$
  + $x^(-1) dot x^(3 slash 2)$
  + $(sqrt(x))^(-1)$
  + $sqrt(a^4)$
  + $root(3, b^6)$
  + $(x^(-2))^3$
  + $(m^(2 slash 3))^3$
  + $(n^(1 slash 3))^2$
  + $sqrt(49a^2)$
  + $root(3, -27x^3)$
  + $64^(-1 slash 3)$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $0^(-1)$
  + $0^(1 slash 2)$
  + $(-4)^(1 slash 2)$
  + $(-8)^(1 slash 3)$
  + $(-1)^(-3)$
  + $(-2)^(-2)$
  + $-2^(-2)$
  + $(-2)^(-3)$
  + $x^0$
  + $(a^(-1))^(-1)$
  + $a^(1 slash 2) dot a^(1 slash 2)$
  + $a^(1 slash 2) + a^(1 slash 2)$
  + $a^(1 slash 2) + a^(1 slash 3)$
  + $sqrt(x^2)$, com $x$ real qualquer
  + $sqrt((-x)^2)$
  + $root(3, -x^3)$
  + $(-x)^(2 slash 3)$
  + $(-x)^(1 slash 3)$
  + $a^(-1) + a^(-1)$
  + $a^(-1) dot a^(-2)$
  + $(a^2)^(-3)$
  + $a^(3 slash 2) slash a^(1 slash 2)$
  + $a^(1 slash 2) slash a^(3 slash 2)$
  + $x^(1 slash 2) dot x^(-1 slash 2)$
  + $1^(-100)$
  + $(-1)^(-100)$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $2^(-3) dot 2^5$
  + $3^(-2) dot 3^4$
  + $x^(-2) dot x^5$
  + $a^4 slash a^(-2)$
  + $(2x)^(-1) dot (2x)^3$
  + $a^2b^(-1)$
  + $16^(3 slash 2) dot 2^(-3)$
  + $27^(2 slash 3) dot 3^(-2)$
  + $(x^(1 slash 2))^3$
  + $(a^(2 slash 3))^3$
  + $sqrt(81x^4) dot x^(-1)$
  + $root(3, 64a^6) dot a^(-1)$
  + $(x^(-1 slash 2))^(-2)$
  + $(a^(-2))^(-1 slash 2)$
  + $b^(5 slash 2) dot b^(-1 slash 2)$
  + $m^(7 slash 3) slash m^(1 slash 3)$
  + $x^(1 slash 2) dot x^(3 slash 2)$
  + $a^(-3) dot a^(3 slash 2)$
  + $8^(-2 slash 3)$
  + $16^(-3 slash 2)$
  + $x^(-1 slash 3) dot x^(4 slash 3)$
  + $y^(2 slash 3) dot y^(-5 slash 3)$
  + $sqrt(36a^2) dot a^(-1)$
  + $root(3, 125b^3) dot b^(-1)$
  + $(4x^2)^(-1 slash 2)$
  + $(root(3, 27m^3))^(-1)$
]
