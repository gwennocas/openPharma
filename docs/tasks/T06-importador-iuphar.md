# T06: importador IUPHAR/BPS Guide to Pharmacology

Escopo: só o importador de alvos e nomenclatura. Sem telas.

## O que fazer

Importe do IUPHAR/BPS (respeitando `docs/sources/iuphar.md`) os dados de alvos do subconjunto inicial: nomenclatura padronizada, família e subtipo, gene, IDs UniProt e IUPHAR, e ligantes endógenos quando disponíveis.

- Reconcilie com os alvos já importados do ChEMBL pelo ID UniProt. Não crie alvos duplicados.
- Quando o IUPHAR trouxer dados de afinidade, importe como observações com a proveniência do IUPHAR, sem fundir com as do ChEMBL.
- Preserve a nomenclatura oficial e guarde sinônimos como sinônimos.

## Testes

Idempotência, reconciliação por UniProt (um alvo, duas fontes, uma linha de alvo), alvo presente só em uma das fontes, registro malformado.

## Pronto quando

- Comando documentado importa o subconjunto sobre o banco da T05.
- Consulta SQL mostra, para H1, o alvo único com identificadores das duas fontes.
- Os testes passam (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
