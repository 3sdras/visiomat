#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font: "STIX Two Math")
#set page(paper: "a4", margin: 2cm)
#set par(justify: true)
#set text(font: "Literata")
#counter(heading).update(6)
= Gabarito
_Trigonometria essencial_
#colunas(quantidade: 4, espacamento: .5cm)[
 #set text(size: 7pt)
 #set par(leading: 1.5em)
 *Diagnóstico*
 #set enum(numbering: "a)", tight: true, spacing: 2.2em)

 + $pi/6$
 + $pi/4$
 + $pi/3$
 + $pi/2$
 + $30°$
 + $45°$
 + $60°$

 + $0$
 + $1$
 + $0$
 + $destaque(1/2)$
 + $destaque(sqrt(3)/2)$
 + $destaque(sqrt(3)/3)$

 + $destaque(sqrt(2)/2)$
 + $destaque(sqrt(2)/2)$
 + $1$
 + $destaque(sqrt(3)/2)$
 + $destaque(1/2)$
 + $sqrt(3)$

 + $1$
 + $0$
 + não existe
 + $1$
 + $sen x$
 + $cos x$
 + $2pi$
 #colbreak()
 *Fixação*
 #set enum(numbering: "a)", tight: true, spacing: 2.2em)

 + $(2pi)/3$
 + $(3pi)/4$
 + $(5pi)/6$
 + $pi$
 + $0$
 + $-1$
 + $0$
 + $-1$
 + $0$
 + não existe

 + $destaque(1/2)$
 + $-destaque(sqrt(3)/2)$
 + $-destaque(sqrt(3)/3)$
 + $destaque(sqrt(2)/2)$
 + $-destaque(sqrt(2)/2)$
 + $-1$

 + $destaque(sqrt(3)/2)$
 + $-destaque(1/2)$
 + $-sqrt(3)$
 + $2pi$
 + $pi$
 + $[-1,1]$
 + $[-1,1]$
 + $RR$
 + $x=k pi$
 + $x=pi/2+k pi$
 #colbreak()
 *Atenção*
 #set enum(numbering: "a)", tight: true, spacing: 2.2em)

 + $-sen x$
 + $cos x$
 + $-tan x$
 + $sen x$
 + $-cos x$
 + $-tan x$
 + $-sen x$
 + $-cos x$
 + $tan x$

 + $-sen x$
 + $cos x$
 + $-tan x$
 + $1$
 + $destaque(1/4)$
 + $destaque(3/4)$
 + $1$
 + $1$

 + $1$
 + $x=k pi$
 + $x=pi/2+k pi$
 + $x=k pi$
 + $x=pi/2+k pi$
 + ímpar
 + par
 + ímpar
 + não
 #colbreak()
 *Avaliação*
 #set enum(numbering: "a)", tight: true, spacing: 2.2em)

 + $1$
 + $0$
 + $0$
 + $destaque(1/2)$
 + $destaque(1/4)$
 + $sen^2x$
 + $cos^2x$
 + $destaque((sen^2x)/(cos x))$
 + $destaque((cos^2x)/(sen x))$
 + $tan^2x$

 + $x=pi/2$
 + $x=pi$
 + $x=pi/4,(5pi)/4$
 + $x=0,pi,2pi$
 + $x=pi/2,(3pi)/2$
 + $x=0,pi,2pi$

 + $pi$
 + $(2pi)/3$
 + $pi/2$
 + $[-2,2]$
 + $[-3,3]$
 + $(0,pi/2) union (pi,(3pi)/2)$
 + $(pi,2pi)$
 + $(pi/2,(3pi)/2)$
 + $cos x$
 + $sen x$
]
