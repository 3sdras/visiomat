// Copia as listas prontas da pasta do professor para o app (ESPEC-v7 §2).
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";

const FROM = "../disciplinas/Calculo-Matematica/listas/Listas - Visiomat";
const TO = "src-tauri/data/oficina";
/** Só os tópicos que o app já sabe resolver: [arquivo do professor, nome no app]. */
const READY = [
  ["01 - Jogo de sinais.typ", "01-lista.typ"],
  ["01 - Gabarito.typ", "01-gabarito.typ"],
  ["02 - Monômios.typ", "02-lista.typ"],
  ["02 - gabarito.typ", "02-gabarito.typ"],
  ["03 - Produtos notáveis.typ", "03-lista.typ"],
  ["03 - gabarito.typ", "03-gabarito.typ"],
  ["04 - Componentes.typ", "04-lista.typ"],
  ["04 - gabarito.typ", "04-gabarito.typ"],
  ["05 - Expoentes negativos e fracionários.typ", "05-lista.typ"],
  ["05 - gabarito.typ", "05-gabarito.typ"],
  ["06 - Módulo.typ", "06-lista.typ"],
  ["06 - gabarito.typ", "06-gabarito.typ"],
  ["07 - Trigonometria essencial.typ", "07-lista.typ"],
  ["07 - gabarito.typ", "07-gabarito.typ"],
  ["08 - Identidades trigonométricas.typ", "08-lista.typ"],
  ["08 - gabarito.typ", "08-gabarito.typ"],
  ["10 - Funções compostas.typ", "10-lista.typ"],
  ["10 - gabarito.typ", "10-gabarito.typ"],
];

/**
 * Arquivos com duas listas (09: exponencial e logaritmos): a segunda começa no `#v(2em, weak: true)`
 * e o seu cabeçalho termina no `#v(1.2em, weak: true)`; vira um tópico à parte com o título dado.
 */
const SPLIT = [
  ["09 - exponencial_logaritmo.typ", "09-lista.typ", "09.1-lista.typ", "Logaritmos"],
  ["09 - gabarito.typ", "09-gabarito.typ", "09.1-gabarito.typ", "Gabarito: Logaritmos"],
];

for (const [src, dst] of READY) {
  copyFileSync(`${FROM}/${src}`, `${TO}/${dst}`);
  console.log(`${src} → ${TO}/${dst}`);
}

for (const [src, first, second, title] of SPLIT) {
  const text = readFileSync(`${FROM}/${src}`, "utf8");
  const cut = text.indexOf("#v(2em, weak: true)");
  const head = "#v(1.2em, weak: true)";
  const start = text.indexOf(head, cut);
  if (cut < 0 || start < 0) throw new Error(`${src}: não achei a segunda lista`);
  writeFileSync(`${TO}/${first}`, text.slice(0, cut));
  writeFileSync(`${TO}/${second}`, `= ${title}\n` + text.slice(start + head.length));
  console.log(`${src} → ${TO}/${first} + ${TO}/${second}`);
}
