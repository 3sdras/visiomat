#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(4)
= Gabarito

_Expoentes negativos e fracionários_

#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 7pt)
  #set par(leading: 1.5em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $destaque(1/2)$
  + $destaque(1/9)$
  + $destaque(1/1000)$
  + $destaque(1/x)$
  + $destaque(1/a^3)$
  + $destaque(1/(2x))$
  + $destaque(1/(9a^2))$
  + $destaque(1/x^3)$
  + $destaque(1/a^3)$
  + $destaque(1/x^6)$
  + $2$
  + $3$
  + $2$
  + $3$
  + $64$
  + $4$
  + $sqrt(x)$
  + $root(3, x)$
  + $a sqrt(a)$
  + $b root(3, b)$
  + $5x$
  + $2a$
  + $destaque(1/sqrt(x))$
  + $destaque(1/root(3, y^2))$
  + $a$
  + $m$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $destaque(1/5)$
  + $destaque(1/x^2)$
  + $a^3$
  + $destaque(1/m^2)$
  + $destaque(1/(4x^2))$
  + $destaque(b/a)$
  + $destaque(1/4)$
  + $destaque(1/3)$
  + $9$
  + $5$
  + $729$
  + $9$
  + $x$
  + $a^2$
  + $b^2$
  + $c$
  + $sqrt(x)$
  + $destaque(1/sqrt(x))$
  + $a^2$
  + $b^2$
  + $destaque(1/x^6)$
  + $m^2$
  + $root(3, n^2)$
  + $7a$
  + $-3x$
  + $destaque(1/4)$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + não existe
  + $0$
  + não existe nos reais
  + $-2$
  + $-1$
  + $destaque(1/4)$
  + $-destaque(1/4)$
  + $-destaque(1/8)$
  + $1$
  + $a$
  + $a$
  + $2sqrt(a)$
  + $sqrt(a)+root(3, a)$
  + $|x|$
  + $x$
  + $-x$
  + $root(3, x^2)$
  + $-root(3, x)$
  + $destaque(2/a)$
  + $destaque(1/a^3)$
  + $destaque(1/a^6)$
  + $a$
  + $destaque(1/a)$
  + $1$
  + $1$
  + $1$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $4$
  + $9$
  + $x^3$
  + $a^6$
  + $4x^2$
  + $destaque(a^2/b)$
  + $8$
  + $1$
  + $x sqrt(x)$
  + $a^2$
  + $9x$
  + $4a$
  + $x$
  + $a$
  + $b^2$
  + $m^2$
  + $x^2$
  + $destaque(1/(a sqrt(a)))$
  + $destaque(1/4)$
  + $destaque(1/64)$
  + $x$
  + $destaque(1/y)$
  + $6$
  + $5$
  + $destaque(1/(2x))$
  + $destaque(1/(3m))$
]
