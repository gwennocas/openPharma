# T16 (H): comparador farmacológico

Escopo: comparador de fármacos. Sem outras funcionalidades.

## O que fazer

Interface para comparar 2 a 5 fármacos simultaneamente, usando dados reais já importados. Pares de demonstração: quetiapina × mirtazapina, vortioxetina × escitalopram, prometazina × hidroxizina, fluoxetina × sertralina, propranolol × metoprolol.

- Seleção de quais propriedades comparar (as que existirem nos dados: afinidade por alvo, seletividade, propriedades físico-químicas; outras entram quando as tarefas correspondentes existirem).
- Visualizações: matriz de afinidade, heatmap, barras em escala logarítmica, perfil de seletividade, tabela comparativa.
- **Regras de comparação**: só compare lado a lado o que é comparável (mesma métrica, e de preferência mesmo tipo de ensaio e espécie). Quando houver mais de uma observação, mostre o intervalo e o número de estudos, sem inventar um valor único. Sem média universal.
- **Aviso de limitações metodológicas** visível quando a comparação mistura espécies, métricas ou tipos de ensaio.
- Dado ausente é distinto de zero (célula vazia marcada, não valor mínimo).
- Nenhum texto do tipo "mais potente", "mais sedativo" ou "melhor". A interface não deduz eficácia clínica a partir de afinidade por um receptor.
- Link de cada célula para as observações que a sustentam.

## Pronto quando

- Comparo pelo menos dois pares de demonstração, com avisos de limitação aparecendo quando devem.
- Testes cobrem a lógica de comparabilidade e de células ausentes (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
