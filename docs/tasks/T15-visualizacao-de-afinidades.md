# T15: visualização de afinidades e divergências entre estudos

Escopo: visualizações de afinidade na página de fármaco e na de alvo. Sem comparador (T16).

## O que fazer

- Gráfico em **escala logarítmica** das observações de um fármaco por alvo, com cada observação como ponto individual (nada de média).
- Qualificadores visíveis: `< 10 nM` aparece como limite (seta ou marcador distinto), não como valor exato.
- Separação visual por métrica (Ki, IC50, EC50...) e por tipo de ensaio (ligação, funcional). Métricas diferentes nunca compartilham o mesmo eixo sem aviso.
- **Painel de divergência**: quando há valores diferentes para o mesmo par fármaco-alvo, mostre lado a lado o que distingue os estudos (espécie, tecido, método, condições, ano, fonte) para o usuário entender por que os valores diferem. Não explique a divergência com texto inventado: mostre os campos que existem e marque os que faltam.
- Dado ausente é distinto de zero. Possíveis duplicatas entre fontes ficam marcadas.
- Cores acessíveis e legíveis nos dois temas. Cada gráfico pode ser visto como tabela.

## Pronto quando

- Na página de quetiapina, o gráfico de H1 e 5-HT2A mostra pontos individuais, métricas separadas e o painel de divergência.
- Testes cobrem a lógica de escala, qualificador e agrupamento (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
