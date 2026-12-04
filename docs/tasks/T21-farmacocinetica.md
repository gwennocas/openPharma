# T21: farmacocinética

Escopo: dados de farmacocinética reais, com fonte. Sem simulação.

## O que fazer

1. **Investigue as fontes primeiro** e escreva `docs/sources/pk.md`: onde existem dados de PK abertos e utilizáveis para os fármacos do subconjunto (rótulos oficiais via DailyMed/openFDA, ChEMBL, literatura aberta via Europe PMC). Para cada uma: licença, formato, cobertura, qualidade e limites. Não use fonte cuja licença não permita o uso. Se uma fonte relevante for fechada ou ambígua, sinalize.
2. **Modele** (migrations e `docs/data-model.md`): biodisponibilidade, meia-vida, volume de distribuição, clearance, ligação a proteínas plasmáticas, Cmax, Tmax, AUC, enzimas e vias envolvidas, metabólitos, excreção. Cada valor com contexto (dose, via, população, condição, estado de jejum etc.), unidade original, fonte e referência.
3. **Importe** apenas o que a fonte realmente traz, para o subconjunto inicial.
4. **Mostre** na página de fármaco, com origem do dado visível. Parâmetro sem fonte aparece como "sem dado", nunca estimado.

## Regras

- Nenhum valor de PK vem de memória do modelo nem é inferido.
- Valores de populações ou condições diferentes coexistem e não são fundidos.
- Nada de recomendação de dose.

## Pronto quando

- Página de quetiapina mostra os parâmetros de PK que a fonte oferece, com contexto e referência, e "sem dado" onde não há.
- Testes de importação e de ausência (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
