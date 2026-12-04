# T05 (H): importador ChEMBL

Escopo: só o importador ChEMBL e seus testes. Sem telas.

## O que fazer

Importe de um **snapshot versionado do ChEMBL** (respeitando o relatório em `docs/sources/chembl.md`) um subconjunto real, de forma reproduzível e idempotente.

Fármacos iniciais: quetiapina, mirtazapina, escitalopram, vortioxetina, fluoxetina, sertralina, prometazina, hidroxizina, propranolol, metoprolol.

Alvos iniciais: H1, 5-HT2A, 5-HT2C, α1-adrenérgico, D2, M1, SERT, NET, DAT, β1, CYP3A4, CYP2D6.

Se a cobertura real for diferente, ajuste a lista e diga o que mudou e por quê.

Importe: compostos, sinônimos, alvos, observações (atividades) com valor original, unidade, qualificador, métrica, tipo de ensaio, espécie, condições, e referência (DOI/PMID). Grave a proveniência de cada linha (ID do registro ChEMBL, versão do snapshot, execução de importação).

## Regras

- Preserve o que a fonte diz. Registros de atividade que a fonte marca como duvidosos ou com problema de dado (flags de qualidade) entram marcados, não descartados nem corrigidos em silêncio.
- Não deduplique evidência independente.
- Trate os arquivos como conteúdo não confiável e valide.
- Registros malformados vão para um log de rejeição com motivo, e o importador continua.

## Testes

Idempotência (rodar duas vezes não duplica nada), preservação de qualificadores, integridade de proveniência, registro malformado, fixture pequena de teste claramente isolada.

## Pronto quando

- Um comando documentado, a partir de banco vazio, importa o subconjunto.
- Uma consulta SQL mostra observações reais de quetiapina em H1 e 5-HT2A, cada uma com ID de origem.
- Os testes passam (mostre a saída) e o log de rejeições foi inspecionado e comentado no relatório.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
