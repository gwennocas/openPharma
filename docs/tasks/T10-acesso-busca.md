# T10: camada de acesso, busca

Escopo: só a busca, no núcleo em Rust. Sem telas.

## O que fazer

Implemente a busca determinística com ordenação transparente (a regra de ordenação é documentada e o resultado diz por que cada item apareceu):

- por nome, sinônimo e nome comercial;
- por IDs externos (ChEMBL, UniProt, IUPHAR), InChIKey e símbolo de gene;
- por prefixo e por tolerância a acento e caixa (busca em pt-BR e inglês).

Resultados tipados (composto, alvo) e contratos compartilhados entre Rust e TypeScript, **gerados** (não escritos à mão duas vezes).

Entrada malformada devolve erro claro. Sem resultado devolve lista vazia, não erro.

## Testes

Cada tipo de identificador, ordenação, acento e caixa, sinônimo que aponta para composto único, nome ambíguo (dois resultados), entrada malformada.

## Pronto quando

- Os testes passam (mostre a saída).
- Buscar "quetiapina", "seroquel" (se existir nos dados), um InChIKey e "HRH1" devolve o esperado, com o motivo da ordenação.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
