#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font:"STIX Two Math")
#set page(paper:"a4",margin:2cm)
#set text(font:"Literata")
#counter(heading).update(7)
= Gabarito
_Identidades trigonométricas_
#colunas(quantidade:4, espacamento:.5cm)[
#set text(size:8pt)
#set par(leading: 1.5em)
*Diagnóstico*
#set enum(numbering:"a)",tight:true,spacing:2.2em)
+ $sen a cos b+cos a sen b$
+ $sen a cos b-cos a sen b$
+ $cos a cos b-sen a sen b$
+ $cos a cos b+sen a sen b$
+ $2sen x cos x$
+ $cos^2x-sen^2x$
+ $cos(2x)$
+ $1$
+ $0$
+ $1$
#colbreak()
*Fixação*
#set enum(numbering:"a)",tight:true,spacing:2.2em)
+ $destaque(sqrt(3)/2)cos x-destaque(1/2)sen x$
+ $destaque(1/2)cos x+destaque(sqrt(3)/2)sen x$
+ $destaque((sqrt(6)+sqrt(2))/4)$
+ $destaque((sqrt(6)-sqrt(2))/4)$
+ $destaque(sen(2x)/2)$
+ $-cos(2x)$
+ $2sen a cos b$
+ $2cos a cos b$
+ $sen(2x)$
+ $cos(2x)$
#colbreak()
*Atenção*
#set enum(numbering:"a)",tight:true,spacing:2.2em)
+ não em geral
+ não em geral
+ $1$
+ $-cos(2x)$
+ $2sen x cos x$
+ $cos^2x-sen^2x$
+ $x=k pi$
+ $x=destaque(pi/2)+k pi$
+ $x=k destaque(pi/2)$
+ $x=destaque(pi/4)+k destaque(pi/2)$
#colbreak()
*Avaliação*
#set enum(numbering:"a)",tight:true,spacing:2.2em)
+ $destaque((sqrt(6)-sqrt(2))/4)$
+ $destaque((sqrt(6)+sqrt(2))/4)$
+ $destaque((sqrt(6)+sqrt(2))/4)$
+ $destaque((sqrt(6)-sqrt(2))/4)$
+ $x=destaque(pi/6),destaque((5pi)/6)$
+ $x=destaque((2pi)/3),destaque((4pi)/3)$
+ $x=destaque(pi/3),destaque((4pi)/3)$
+ $sen^2a-sen^2b$
+ $cos^2a-sen^2b$
+ $destaque((sen^2(2x))/4)$
]
