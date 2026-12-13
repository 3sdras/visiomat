#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper:"a4", margin:2cm)
#set text(font:"Literata")
#counter(heading).update(7)
= Identidades trigonométricas

*Soma e diferença:* 

$sen(a+b)=sen a cos b + cos a sen b$ 

$sen(a-b)=sen a cos b - cos a sen b$ 

$cos(a+b)=cos a cos b - sen a sen b$ 

$cos(a-b)=cos a cos b + sen a sen b$.  

*Arco duplo:* 

$sen(2x)=2sen x cos x$ 

$cos(2x)=cos^2x-sen^2x$.  

*Produto–soma:* 

$2sen a cos b=sen(a+b)+sen(a-b)$ 

$2cos a cos b=cos(a+b)+cos(a-b)$.

#colunas(quantidade:4, espacamento:.5cm)[
#set text(size:8pt)
#set par(leading: 1.5em)
*Diagnóstico*
#set enum(numbering:"a)", tight:true)
+ $sen(a+b)$
+ $sen(a-b)$
+ $cos(a+b)$
+ $cos(a-b)$
+ $sen(2x)$
+ $cos(2x)$
+ $cos^2x-sen^2x$
+ $sen(destaque(pi/6)+destaque(pi/3))$
+ $cos(destaque(pi/6)+destaque(pi/3))$
+ $sen(destaque(pi/4)+destaque(pi/4))$
#colbreak()
*Fixação*
#set enum(numbering:"a)", tight:true)
+ $sen(destaque(pi/3)-x)$
+ $cos(x-destaque(pi/3))$
+ $sen(destaque(pi/4)+destaque(pi/6))$
+ $cos(destaque(pi/4)+destaque(pi/6))$
+ $sen x cos x$
+ $sen^2x-cos^2x$
+ $sen(a+b)+sen(a-b)$
+ $cos(a+b)+cos(a-b)$
+ $2sen x cos x$
+ $2cos^2x-1$
#colbreak()
*Atenção*
#set enum(numbering:"a)", tight:true)
+ $sen(x+y)=sen x+sen y$?
+ $cos(x+y)=cos x+cos y$?
+ $sen^2x+cos^2x$
+ $sen^2x-cos^2x$
+ $sen(2x)$
+ $cos(2x)$
+ Resolva $sen x=0$.
+ Resolva $cos x=0$.
+ Resolva $sen(2x)=0$.
+ Resolva $cos(2x)=0$.
#colbreak()
*Avaliação*
#set enum(numbering:"a)", tight:true)
+ $sen(destaque(pi/12))$
+ $cos(destaque(pi/12))$
+ $sen(destaque((5pi)/12))$
+ $cos(destaque((5pi)/12))$
+ Resolva $sen x=destaque(1/2)$ em $[0,2pi]$.
+ Resolva $cos x=-destaque(1/2)$ em $[0,2pi]$.
+ Resolva $tan x=sqrt(3)$ em $[0,2pi]$.
+ $sen(a+b)sen(a-b)$
+ $cos(a+b)cos(a-b)$
+ $sen^2x cos^2x$
]
