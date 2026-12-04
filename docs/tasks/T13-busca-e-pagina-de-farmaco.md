# T13: busca universal e página de fármaco

Escopo: só estas duas telas, usando a camada de acesso e os componentes base existentes.

## O que fazer

1. **Busca universal** na tela inicial: resultados agrupados por tipo, mostrando por que cada item apareceu.
2. **Página de fármaco**: identificação (nomes, sinônimos, IDs, InChIKey, SMILES), estrutura 2D via RDKit.js, relações com outros compostos (sal, enantiômero, metabólito...), e tabela de observações experimentais.

Na tabela de observações, cada linha mostra: valor original com qualificador, unidade, métrica, tipo de ensaio, espécie, tipo de origem do dado e link para a fonte. Dado ausente é visualmente distinto de zero. Se houver valores diferentes para o mesmo par fármaco-alvo, mostre todos, sem fundir, e marque possíveis duplicatas entre fontes.

Seções cujos dados ainda não existem (farmacocinética, interações...) aparecem como "ainda sem dados nesta versão", nunca preenchidas com texto inventado.

## Pronto quando

- Do app aberto, busco "quetiapina", abro a página e vejo observações reais com fonte rastreável.
- Os testes dos componentes críticos passam (mostre a saída).
- Você conferiu a interface rodando de verdade.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
