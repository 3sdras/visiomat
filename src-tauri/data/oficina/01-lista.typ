#import "@preview/ferrmat:0.1.2": *
// #set text(font: "Lexend")

#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")

= Jogo de sinais

  Determine o sinal de cada expressão. Onde não for indicado, considere as variáveis todas positivas.


#colunas(quantidade: 4, espacamento: 0.5cm)[
  #set text(size: 9pt)
  #set par(leading: 1em)

  *Diagnóstico*

  #set enum(numbering: "a)", tight: true)
  + $(-3) dot 5$
  + $(-7) dot (-2)$
  + $12 dot (-4)$
  + $(-15) dot (-3)$
  + $(-2) dot 3 dot 4$
  + $(-1) dot (-5) dot 2$
  + $(-2) dot (-3) dot (-4)$
  + $(-4) dot (-1) dot (-2) dot 6$
  + $(-8) dot 2 dot (-3)$
  + $(-9) dot (-3) dot (-1)$
  + $(-2)^2 dot (-5)$
  + $(-2)^3 dot (-5)$
  + $(-3)^4 dot (-2)^5$
  + $(-1)^17 dot (-1)^8$
  + $(-7)^2 dot (-7)$
  + $(-5)^4 dot (-5)^3$
  + $(-2)^3 dot (-2)^3$
  + $(-3)^2 dot (-3)^4$
  + $(-a) dot b$
  + $a dot (-b)$
  + $(-a) dot (-b) dot (-c) dot (-d)$
  + $x dot (-y)$
  + $(-m) dot (-n)$
  + $p^2 dot (-q^3)$
  + $(-r)^5 dot s^4$
  + $(-u) dot (-v) dot w$

  #colbreak()

  *Fixação*

  #set enum(numbering: "a)", tight: true)
  + $(-6) dot 4 dot (-1)$
  + $(-2) dot (-3) dot 5 dot (-7)$
  + $18 dot (-3) dot (-2)$
  + $(-24) dot 6 dot (-2)$
  + $(-5)^2 dot (-4)^3$
  + $(-2)^6 dot (-3)^5$
  + $(-7)^2 dot (-2)^3$
  + $(-4)^3 dot (-2)^5$
  + $(-3a) dot (-4b)$
  + $(-2x) dot 7y$
  + $(-a)^2 dot b$
  + $(-x)^3 dot (-y)^2$
  + $(-m) dot n dot (-p)$
  + $r^3 dot (-s)^4$
  + $(-k)^7 dot (-k)^8$
  + $(-a b)^3 dot (c d)^2$
  + $(-2a^2 b) dot 3c$
  + $(-x y^2)^3 dot (-x^2 y)$
  + $(-m^2 n)^4 dot (-m n^3)^3$
  + $(-3p q) dot (-2p^2 q^3)$
  + $(-a)^2 dot (-b)^3 dot c^4$
  + $(-r s)^5 dot (-r)^2 dot s^3$
  + $(-u v w)^2 dot (-u)^3$
  + $(-2k)^5 dot (-k)^4$
  + $(-a b c)^3 dot (-a b)^2$
  + $(-r^2 s)^3 dot (-r s^2)^4$


  #colbreak()

  *Atenção*

  #set enum(numbering: "a)", tight: true)
  + $-2^2$
  + $(-2)^2$
  + $-(-2)^3$
  + $(-2^3)$
  + $(-3)^0$
  + $0 dot (-8) dot (-2)$
  + $0 dot (-5)$
  + $-(-3)^2$
  + $(-3) dot 0^2$
  + $(-1)^0$
  + $(-2)^2 dot (-2)^3$
  + $(-a)^2 dot (-a)$
  + $x^2 dot x$
  + $(-x)^3 dot x^2$
  + $(-1)^n$, com $n$ par
  + $(-1)^n$, com $n$ ímpar
  + $(-a b)^2$
  + $(-x y)^3$
  + $(-2a)^4 dot (-b)^5$
  + $(-m)^3 dot (-n)^2 dot (-p)$
  + $(-x)^n$, com $x > 0$ e $n$ par
  + $(-x)^n$, com $x > 0$ e $n$ ímpar
  + $(-a^2 b)^3$
  + $(-r s)^2 dot (-r)^3$
  + $(-2x y)^3 dot (-x)^2$
  + $(-u v)^0$

  #colbreak()

  *Avaliação*

  #set enum(numbering: "a)", tight: true)
  + $(-2)^5 dot (-3)^4 dot (-6)^3$
  + $(-4)^7 dot 2^5 dot (-8)^3 dot (-1)^6$
  + $(-3)^4 dot (-5)^3 dot (-15)$
  + $(-3)^4 dot (-2)^3$
  + $(-a)^5 b^4 dot c^3 dot (-d)^2$
  + $(-x y)^3 dot (x (-y))^2$
  + $(-m)^2 n^3 dot (-m) n^4$
  + $(-p q)^2 dot (-p)^3 q$
  + $(-a)^3 dot b^2 dot (-a b)$
  + $(-r)^(2 n + 1) dot s^(3 n)$, com $n in NN$
  + $(-u)^(n+1) dot v^(2 n - 1)$, $n$ par
  + $(-1)^(n^2 + n + 1)$, com $n in ZZ$
  + $(-a b^2)^3 dot (-a^2 b)^4$
  + $(-x^2 y)^5 dot (-x y^3)^2$
  + $(-2m n)^3 dot (-3m^2 n^2)^4$
  + $(-p q r)^5 dot (-p)^2 dot q^3$
  + $(-a)^(2 n) dot (-b)^(2 n + 1)$, com $n in NN$
  + $(-x y)^(n+1) dot (-x)^n$, com $n$ ímpar
  + $(-u v)^n dot (-u)^n dot (-v)^n$, com  $n in NN$
  + $(-r)^(n^2) dot s^(n^2 + 1)$, com $n$ ímpar
  + $(-a b)^4 dot (-a)^3 dot (-b)^5$
  + $(-x)^6 dot (-y)^7 dot (-z)^8$
  + $(-2a b)^3 dot (-3a)^2 dot (-b)^4$
  + $(-m n)^5 dot (-m^2)^3 dot (-n^3)^2$
  + $(-a^2 b^3)^2 dot (-a b^2)^5$
  + $(-x y z)^3 dot (-x^2 y)^4 dot (-z)^5$

]
