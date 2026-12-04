# T18 (H): complexos proteína-ligante e sítios de ligação

Escopo: complexos experimentais e resíduos de interação. Sem docking.

## O que fazer

- Para estruturas do PDB com ligante, mostre o complexo no Mol* com o ligante destacado e o sítio de ligação em volta.
- Liste os **resíduos em contato** com o ligante, calculados a partir da estrutura (critério de distância documentado) e rotulados como "calculado pela aplicação a partir da estrutura PDB X". Não é afirmação experimental de interação.
- Interações específicas (ligação de hidrogênio, contato hidrofóbico etc.) só se vierem de ferramenta ou critério documentado; sempre rotuladas como calculadas.
- Ligue o ligante do PDB ao composto do banco quando a correspondência for confiável (por identificador). Se for ambígua, não ligue e liste como pendente.
- **Não faça docking nem apresente predição como experimento.** Se houver algo computacional, o rótulo diz.
- Selecione a estrutura certa: priorize pelo alvo, espécie e resolução, e mostre por que aquela foi escolhida.

## Pronto quando

- Para pelo menos um alvo do subconjunto com complexo experimental real, vejo ligante, sítio e lista de resíduos, com PDB ID, resolução e rótulo de "calculado".
- Testes cobrem o cálculo de contatos em estrutura pequena de referência (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
