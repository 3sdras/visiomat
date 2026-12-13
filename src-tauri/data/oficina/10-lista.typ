#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font:"STIX Two Math")
#set page(paper:"a4",margin:2cm)
#set text(font:"Literata")
#counter(heading).update(9)
= Funções compostas

Para funções $f$ e $g$, $(f∘g)(x)=f(g(x))$. Atenção: em geral, $f∘g != g∘f$.
#colunas(quantidade:4, espacamento:.5cm)[
#set text(size:8pt)
#set par(leading:1.5em)
#let enunciado(f, g, pergunta) = grid(
  columns: (1fr),
  row-gutter: .9em,
  [#f],
  [#g],
  [#pergunta],
)
#let enunciado-uma(definicao, pergunta) = grid(
  columns: (1fr),
  row-gutter: .5em,
  [#definicao],
  [#pergunta],
)
*Diagnóstico*
#set enum(numbering:"a)",tight:true)
+ #enunciado([$f(x)=2x+1$], [$g(x)=x^2$], [$(f∘g)(2)$])
+ #enunciado([$f(x)=x^2$], [$g(x)=x-3$], [$(g∘f)(2)$])
+ #enunciado([$f(x)=3x$], [$g(x)=x+4$], [$(f∘g)(1)$])
+ #enunciado([$f(x)=x-1$], [$g(x)=2x$], [$(f∘g)(-2)$])
+ #enunciado([$f(x)=x^2+1$], [$g(x)=2x$], [$(g∘f)(1)$])
+ #enunciado([$f(x)=destaque(1/x)$], [$g(x)=x+1$], [$(f∘g)(1)$])
+ #enunciado([$f(x)=sqrt(x)$], [$g(x)=x+5$], [$(f∘g)(4)$])
+ #enunciado([$f(x)=x-2$], [$g(x)=x^2$], [$(g∘f)(3)$])
+ #enunciado([$f(x)=-x$], [$g(x)=x+7$], [$(f∘g)(-1)$])
+ #enunciado([$f(x)=x^3$], [$g(x)=x-1$], [$(f∘g)(2)$])
#colbreak()
*Fixação*
#set enum(numbering:"a)",tight:true)
+ #enunciado([$f(x)=2x+1$], [$g(x)=x^2$], [$(f∘g)(x)$])
+ #enunciado([$f(x)=2x+1$], [$g(x)=x^2$], [$(g∘f)(x)$])
+ #enunciado([$p(x)=x+3$], [$q(x)=destaque(1/x)$], [$(p∘q)(x)$])
+ #enunciado([$p(x)=x+3$], [$q(x)=destaque(1/x)$], [$(q∘p)(x)$])
+ #enunciado([$f(x)=x^2-1$], [$g(x)=x+1$], [$(f∘g)(x)$])
+ #enunciado([$f(x)=x^2-1$], [$g(x)=x+1$], [$(g∘f)(x)$])
+ #enunciado([$f(x)=sqrt(x)$], [$g(x)=x+4$], [$(f∘g)(x)$])
+ #enunciado([$f(x)=sqrt(x)$], [$g(x)=x+4$], [$(g∘f)(x)$])
+ #enunciado([$f(x)=3x$], [$g(x)=x-2$, $h(x)=x^2$], [$(f∘g∘h)(x)$])
+ #enunciado([$f(x)=x+1$], [$g(x)=2x$], [$(f∘g∘f)(x)$])
#colbreak()
*Atenção*
#set enum(numbering:"a)",tight:true)
+ $f∘g=g∘f$ para quaisquer funções? 
+ #enunciado([$f(x)=sqrt(x)$], [$g(x)=x-4$], [domínio de $f∘g$])
+ #enunciado([$f(x)=destaque(1/x)$], [$g(x)=x-2$], [domínio de $f∘g$])
+ #enunciado([$f(x)=x^2$], [$g(x)=sqrt(x)$], [domínio de $g∘f$])
+ #enunciado([$f(x)=x^2$], [$g(x)=sqrt(x)$], [$(f∘g)(x)$])
+ #enunciado([$f(x)=x^2$], [$g(x)=sqrt(x)$], [$(g∘f)(x)$])
+ #enunciado-uma([Se $f(x)=x+1$], [calcule $(f∘f)(x)$])
+ #enunciado-uma([Se $f(x)=-x$], [calcule $(f∘f)(x)$])
+ #enunciado-uma([$f(x)=destaque(1/x)$], [calcule $(f∘f)(x)$])
+ #enunciado([$f(x)=x+2$], [$g(x)=2x+1$], [$(f∘g)(x)$ e $(g∘f)(x)$ são iguais?])
#colbreak()
*Avaliação*
#set enum(numbering:"a)",tight:true)
+ #enunciado([$f(x)=2x+1$], [$g(x)=x-3$], [resolva $(f∘g)(x)=7$])
+ #enunciado([$f(x)=x^2$], [$g(x)=x+1$], [resolva $(f∘g)(x)=9$])
+ #enunciado([$f(x)=sqrt(x)$], [$g(x)=2x-1$], [domínio de $f∘g$])
+ #enunciado([$f(x)=destaque(1/x)$], [$g(x)=x^2-4$], [domínio de $f∘g$])
+ #enunciado([$f(x)=x^2+1$], [$g(x)=3x$], [resolva $(g∘f)(x)=15$])
+ #enunciado([$f(x)=x-1$], [$g(x)=x^2$], [resolva $(g∘f)(x)=4$])
+ #enunciado([$f(x)=2x$], [$g(x)=x+1$], [encontre $x$ tal que $(f∘g)(x)=(g∘f)(x)$])
+ #enunciado([$f(x)=x^2$], [$g(x)=x+2$], [resolva $(f∘g)(x)=0$])
+ #enunciado([$f(x)=sqrt(x+1)$], [$g(x)=x^2$], [calcule $(f∘g)(x)$])
+ #enunciado([$f(x)=x+1$], [$g(x)=destaque(1/x)$], [resolva $(f∘g)(x)=2$])
]
