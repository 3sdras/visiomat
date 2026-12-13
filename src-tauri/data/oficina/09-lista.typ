#import "@preview/ferrmat:0.1.2": *
#show: tema-periodico-ardosia
#show math.equation: set text(font:"STIX Two Math")
#set page(paper:"a4",margin:2cm)
#set text(font:"Literata")
#counter(heading).update(8)
= Função exponencial

Considere $a^x$, com $a>0$ e $a != 1$. Resolva em $RR$.
#colunas(quantidade:4, espacamento:.5cm)[
#set text(size:8pt)
#set par(leading: 1.5em)
*Diagnóstico*
#set enum(numbering:"a)",tight:true)
+ $2^0$
+ $2^1$
+ $2^3$
+ $10^2$
+ $(destaque(1/2))^0$
+ $(destaque(1/2))^3$
+ $3^(-2)$
+ $4^(1 slash 2)$
+ $8^(1 slash 3)$
+ $2^x=8$
#colbreak()
*Fixação*
#set enum(numbering:"a)",tight:true)
+ $3^x=27$
+ $5^x=destaque(1/25)$
+ $4^x=2$
+ $8^x=2$
+ $9^x=3$
+ $27^x=3$
+ $2^(x+1)=16$
+ $3^(2x)=81$
+ $5^(x-1)=25$
+ $4^(x+2)=1$
#colbreak()
*Atenção*
#set enum(numbering:"a)",tight:true)
+ Domínio de $2^x$
+ Imagem de $2^x$
+ $2^x=0$?
+ $2^x<0$?
+ Intercepto de $2^x$
+ Assíntota horizontal de $2^x$
+ $2^x$ cresce ou decresce?
+ $(destaque(1/2))^x$ cresce ou decresce?
+ $2^x=2^y$
+ $(destaque(1/3))^x=(destaque(1/3))^y$
#colbreak()
*Avaliação*
#set enum(numbering:"a)",tight:true)
+ $2^(x+2)=32$
+ $3^(x-1)=destaque(1/9)$
+ $4^(2x)=64$
+ $8^(x-1)=destaque(1/4)$
+ $9^(x+1)=27$
+ $27^(2x)=9$
+ $2^x+2^x=16$
+ $3^x-destaque(3^x/3)=18$
+ $2^(x+1)-2^x=8$
+ $5^x=125$
]

