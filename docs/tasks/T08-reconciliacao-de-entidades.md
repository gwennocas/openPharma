# T08 (H): reconciliação de entidades e relações entre compostos

Escopo: reconciliar compostos entre fontes e modelar relações entre eles. Sem telas.

## O que fazer

1. **Reconciliação de compostos entre fontes** usando InChIKey (e os blocos dele: conectividade e estereoquímica) e IDs externos.
2. **Relações explícitas** entre compostos, usando a tabela do modelo: sal ↔ forma parental, enantiômero ↔ racemato (ex.: escitalopram ↔ citalopram), pró-fármaco ↔ ativo, fármaco ↔ metabólito (ex.: quetiapina ↔ norquetiapina).
3. **Nada de fusão automática.** Cada relação tem tipo, direção e proveniência (de onde veio a afirmação). Casos ambíguos vão para um relatório de revisão humana, não são resolvidos por palpite.
4. **Relatório** `docs/reconciliation-report.md` (gerado): quantos compostos reconciliados, quantas relações por tipo, casos ambíguos pendentes.

## Testes

Casos reais de referência: escitalopram × citalopram, quetiapina × norquetiapina, um sal e sua forma parental. Também um caso ambíguo que deve cair no relatório e não ser unificado.

## Pronto quando

- Comando documentado roda a reconciliação sobre o banco existente.
- Consulta mostra as relações dos casos de referência com tipo e fonte.
- O relatório de ambiguidades existe e foi comentado.
- Os testes passam (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
