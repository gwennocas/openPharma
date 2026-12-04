# T20 (H): grafo interativo

Escopo: a interface do grafo sobre o modelo da T19.

## O que fazer

- Grafo interativo (Cytoscape.js como ponto de partida; avalie alternativa com renderização em WebGL se ficar lento com grafos grandes, e registre em ADR com medição).
- Selecionar nó, **expandir conexões** sob demanda (sem carregar o grafo inteiro), filtrar por tipo de nó e de relação, ver subgrafo.
- Painel lateral com os **dados que fundamentam a aresta** selecionada: tipo semântico, direção, origem do dado, observações e referências com link.
- Estilo visual distingue tipo de nó e tipo de relação, e a origem do dado (experimental vs computacional). Nenhuma aresta de associação parece causal.
- Entrada e saída: abrir o grafo a partir de uma página de fármaco ou de alvo, e voltar da aresta para a página.
- Desempenho medido com subgrafos de tamanhos crescentes; limites e comportamento quando o subgrafo é grande demais (avisar, em vez de travar).
- Acessível por teclado e com alternativa em lista para quem não usa o grafo visual.

## Pronto quando

- Abro o grafo de quetiapina, expando H1 e CYP3A4 (se houver dados), e vejo as evidências de cada aresta.
- Testes cobrem a lógica de expansão e filtros (mostre a saída), e o relatório traz medições de desempenho.
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
