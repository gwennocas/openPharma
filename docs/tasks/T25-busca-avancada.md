# T25: busca avançada (subestrutura e propriedades)

Escopo: busca por estrutura e por propriedades, sobre os compostos do banco.

## O que fazer

- **Subestrutura e similaridade** por SMILES ou desenho, usando RDKit.js (WASM). Meça o desempenho com o número real de compostos. Se não escalar, rode em worker, pré-calcule fingerprints no banco e documente; só proponha sidecar nativo se a medição mostrar necessidade, e registre em ADR.
- **Filtros por propriedades** (massa molecular, logP, doadores e aceptores de H, etc.) com valores calculados pela aplicação e **rotulados como calculados**.
- **Filtros por alvo e por afinidade** (ex.: compostos com Ki abaixo de X em H1), com a regra clara de que o filtro age sobre observações individuais, respeitando métrica e qualificador (`< 10 nM` não é "10 nM").
- Ordenação e filtros transparentes: a tela diz como o resultado foi ordenado e filtrado.
- Entrada inválida (SMILES quebrado) devolve erro claro.

## Pronto quando

- Busco por uma subestrutura (ex.: um anel conhecido) e filtro por propriedade e por afinidade, com resultados corretos conferidos manualmente em amostra.
- Testes de subestrutura, de filtro com qualificador e de entrada inválida (mostre a saída), e medições de desempenho no relatório.
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
