# T19: modelo de relações e consultas de vizinhança

Escopo: o modelo de dados e as consultas do grafo. Sem interface do grafo (T20).

## O que fazer

- **Tabela de arestas** com: tipo semântico explícito (ex.: liga-se a, é substrato de, é metabólito de, inibe, é relacionado a), direção quando aplicável, origem do dado (experimental, curada, computacional...) e referências.
- Nós: compostos, alvos, genes, metabólitos e referências. Outros tipos de nó (vias, efeitos) entram quando as tarefas correspondentes existirem.
- Popule as arestas a partir dos dados reais já no banco (observações, relações entre compostos). Não crie aresta sem evidência no banco.
- Relação de associação ou correlação **não** pode ser guardada com tipo causal. Cada tipo tem definição escrita em `docs/graph-model.md`.
- **Consultas de vizinhança** com profundidade, filtro por tipo de relação e limite, eficientes em máquina modesta (SQL recursivo ou equivalente; meça).
- Cada aresta resolve para as observações ou referências que a sustentam.

## Testes

Vizinhança de profundidade 1 e 2, filtros, direção, aresta sem evidência é rejeitada, desempenho medido em número de nós e arestas reais.

## Pronto quando

- Consulto os vizinhos de quetiapina e de H1 e cada aresta mostra tipo, direção e evidências.
- Testes passam (mostre a saída), com tempos de consulta no relatório.
- `docs/graph-model.md` existe.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
