#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font:"STIX Two Math")
#set page(paper:"a4",margin:2cm)
#set text(font:"Literata")
#counter(heading).update(9)
= Gabarito: Funções compostas

#colunas(quantidade:4, espacamento:.5cm)[
#set text(size:8pt)
#set par(leading:1.5em)
*Diagnóstico*
#set enum(numbering:"a)",tight:true)
+ $9$
+ $1$
+ $15$
+ $-5$
+ $4$
+ $destaque(1/2)$
+ $3$
+ $1$
+ $-6$
+ $1$
#colbreak()
*Fixação*
#set enum(numbering:"a)",tight:true)
+ $2x^2+1$
+ $(2x+1)^2$
+ $destaque(1/x)+3$
+ $destaque(1/(x+3))$
+ $x^2+2x$
+ $x^2$
+ $sqrt(x+4)$, $x>=-4$
+ $sqrt(x)+4$, $x>=0$
+ $3x^2-6$
+ $2x+3$
#colbreak()
*Atenção*
#set enum(numbering:"a)",tight:true)
+ não
+ $x>=4$
+ $x!=2$
+ $RR$
+ $x$, $x>=0$
+ $abs(x)$
+ $x+2$
+ $x$
+ $x$, $x!=0$
+ não
#colbreak()
*Avaliação*
#set enum(numbering:"a)",tight:true)
+ $x=6$
+ $x=2$ ou $x=-4$
+ $x>=destaque(1/2)$
+ $x!=-2$ e $x!=2$
+ $x=2$ ou $x=-2$
+ $x=3$ ou $x=-1$
+ sem solução
+ $x=-2$
+ $sqrt(x^2+1)$
+ $x=1$
]
