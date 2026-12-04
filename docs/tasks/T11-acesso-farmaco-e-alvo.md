# T11: camada de acesso, fármaco e alvo

Escopo: consultas de detalhe, no núcleo em Rust. Sem telas.

## O que fazer

- **Fármaco**: dados do composto, identificadores, sinônimos, relações com outros compostos (tipo e fonte) e observações com proveniência completa.
- **Alvo**: dados do alvo, identificadores e observações dos compostos que interagem com ele.
- Paginação e ordenação nas listas de observações.
- Cada observação chega com: valor original, unidade, qualificador, métrica, tipo de ensaio, espécie, condições, tipo de origem do dado, fonte, ID de origem, referência e relações de possível duplicata.
- Dado ausente chega como ausente (`null`/`None` tipado), nunca como zero.

Contratos tipados gerados para TypeScript.

## Testes

Composto sem observações, alvo sem ligantes, composto com relações, observações de duas fontes para o mesmo par, paginação, ausência preservada ponta a ponta.

## Pronto quando

- Os testes passam (mostre a saída).
- Pedir a página de quetiapina devolve observações reais em H1 e 5-HT2A com fonte e ID de origem.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
