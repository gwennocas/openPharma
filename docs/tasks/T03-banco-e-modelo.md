# T03: banco local e modelo de dados v0

Escopo: escolha do banco, migrations e documentação do modelo. Sem importador, sem telas.

## O que fazer

1. **Banco local.** Decida entre SQLite e PostgreSQL embutido pesando instalação sem fricção, desempenho em máquina modesta e necessidades futuras (busca textual, grafo). Registre em ADR.
2. **Migrations** (e `docs/data-model.md`, que deve bater com elas) cobrindo no mínimo:
   - compostos, identificadores (InChIKey, SMILES, IDs externos) e sinônimos;
   - relações entre compostos, tipadas: sal, forma parental, enantiômero, racemato, pró-fármaco, metabólito;
   - alvos, genes e identificadores (UniProt, IUPHAR, ChEMBL);
   - observações experimentais: valor original, unidade original, qualificador (`<`, `>`, `~`, `=`, intervalo), métrica, tipo de ensaio, espécie, tecido, condições, método, tipo de origem do dado (experimental, computacional, etc.);
   - valor normalizado como coluna derivada, separada do original;
   - referências (DOI, PMID);
   - registros brutos de origem, snapshots e execuções de importação.
3. **Integridade.** Chaves estrangeiras, restrições e índices. Teste que as migrations rodam do zero.

## Regras

- Valor normalizado nunca substitui o original.
- Várias observações para o mesmo par composto-alvo são esperadas.
- Dado ausente é `NULL`, nunca zero.

## Pronto quando

- As migrations rodam do zero e o ADR do banco existe.
- `docs/data-model.md` bate com o schema real.
- Existe teste de integridade referencial (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
