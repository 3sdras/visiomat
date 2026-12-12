#import "@preview/ferrmat:0.1.2": *

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

#counter(heading).update(1)
= Monômios

Simplifique cada expressão. Onde não for indicado, considere as variáveis positivas.

#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 8pt)
  #set par(leading: 2.3em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $3x + 5x$
  + $7a - 2a$
  + $-4m + 9m$
  + $6p - 10p$
  + $2x^2 + 3x^2$
  + $8y^3 - y^3$
  + $3a b + 5a b$
  + $9a^2 b - 4a^2 b$
  + $4x dot 3x$
  + $(-2a) dot 5a^2b$
  + $3m n dot (-4m^2n)$
  + $(-5x^2y) dot (-2x y^3)$
  + $destaque((12x^3)/(3x))$
  + $destaque((-15a^3b^2)/(5a b))$
  + $destaque((18m^4n^3)/(-6m^2n))$
  + $(2x)^3$
  + $(-3a^2)^2$
  + $(-2x y)^3$
  + $sqrt(49x^2)$
  + $sqrt(16a^4b^2)$
  + $root(3, 27x^3)$
  + $root(3, -8a^6b^3)$
  + $2x + 3y$
  + $5a^2b - 5a b^2$
  + $(-x)^2$
  + $-sqrt(25m^2n^4)$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $4x + (-7x)$
  + $-5a^2 + 11a^2$
  + $3x y - 8x y$
  + $12m^3n + 5m^3n$
  + $-4p^2q - 6p^2q$
  + $5a dot (-3a^2)$
  + $(-2x^2y) dot (-4x y^2)$
  + $6m n^2 dot 3m^2n$
  + $destaque((20a^4b^3)/(5a b))$
  + $destaque((-24x^5y^2)/(-6x^2y))$
  + $destaque((27p^3q^6)/(9p q^2))$
  + $(-2x^2)^3$
  + $(3a b^2)^2$
  + $(-4m^2n)^2$
  + $sqrt(81x^4)$
  + $sqrt(25a^6b^2)$
  + $root(3, 8x^6)$
  + $root(3, -27m^3n^6)$
  + $2x^2 + 7x^2 - 3x^2$
  + $5a^2b - 2a^2b + 8a^2b$
  + $-3x y + 5x y - 4x y$
  + $2x dot 3x^2 dot (-x)$
  + $(-4a^2) dot (-2a b) dot 3b^2$
  + $destaque((12x^4y^3)/(-3x^2y)) dot (-2x)$
  + $sqrt(36a^4) dot (-2a)$
  + $root(3, -8b^3) dot (-3b^2)$

  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $3x^2 + 5x$
  + $7a^2 - (-3a^2)$
  + $4x - 9x$
  + $-2a - 5a$
  + $3x^2 dot 2x^3$
  + $(-3x)^2$
  + $-3x^2$
  + $(-3x^2)^2$
  + $x^3 dot x^2$
  + $x^3 + x^2$
  + $destaque((12x^5)/(-3x^2))$
  + $(-2a^3b)^2$
  + $sqrt(36x^4y^2)$
  + $root(3, 64a^6b^3)$
  + $sqrt(x^2)$
  + $root(3, -x^3)$
  + $sqrt(49a^2b^4)$
  + $-(-2x)^2$
  + $(2x^2)^3 dot (-x)^2$
  + $(-2x)^3 dot (-x)^2$
  + $destaque((3a^2b)^2/(3a b))$
  + $destaque((-12a^5b^3)/(-3a^2b))$
  + $sqrt(16x^6)$
  + $root(3, -125x^6y^3)$
  + $0x^5$
  + $sqrt(0x^2)$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $(3x^2) dot (-2x^3) + 5x^5$
  + $(-4a^2b) dot (-3a b^2) - 2a^3b^3$
  + $destaque((18x^5y^3)/(-3x^2y)) dot (-2x)$
  + $destaque((-2m^2n)^3/(-2m n)^2)$
  + $(-3a^2b)^2 dot (-2a b^2)^3$
  + $((2x)^3)^2$
  + $sqrt(81m^4n^2) dot root(3, -8m^3n^3)$
  + $(-x^2)^3 dot (-x)^4$
  + $(-2a)^4 - 6a^4$
  + $5x^3y - (-2x^3y) - 7x^3y$
  + $destaque((-3p^2q)^2/(3p q))$
  + $sqrt(64x^8y^6)$
  + $destaque(sqrt(144a^6b^4)/(-2a b))$
  + $root(3, 125a^9b^6)$
  + $((-2x y)^2)^3$
  + $(-2x^3)^2 dot (3x)^3$
  + $destaque((24a^5b^4)/(-6a^2b)) dot (-a b^2)$
  + $sqrt(36x^4) dot root(3, -27x^3)$
  + $-sqrt(49a^2b^2) dot (-a b)$
  + $root(3, -8m^6n^3) dot sqrt(9m^2)$
  + $2a^2b + (-3a^2b) + 5a^2b$
  + $(-a b)^3 dot (-a)^2 dot (-b)^5$
  + $destaque((sqrt(16a^4b^2))^3/root(3, 8a^3b^3))$
  + $(-2x^2y)^2 dot (-x y^2)^3$
  + $root(3, -27x^6y^3) dot (-3x^2y^2)$
  + $root(3, -64x^6y^3) dot (-x y^2)$

]
