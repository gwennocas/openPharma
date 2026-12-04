# T22 (H): interações medicamentosas

Escopo: interações baseadas em evidência, com fonte e metodologia. Esta é a tarefa de maior risco do projeto: leia as regras com atenção.

## O que fazer

1. **Investigue as fontes primeiro** e escreva `docs/sources/ddi.md`. Candidatas: tabelas de substratos, inibidores e indutores de enzimas e transportadores publicadas por agências reguladoras (ex.: FDA), rótulos oficiais (DailyMed/openFDA), literatura aberta. Verifique licença, formato e metodologia de cada uma. Bases fechadas ou de licença incompatível não entram.
2. **Modele** interações distinguindo: farmacocinética × farmacodinâmica, inibição × indução enzimática, competição por via metabólica, transportadores, efeito aditivo × antagônico, teórica × clinicamente documentada.
3. **Importe** apenas o que a fonte afirma, com a classificação **dela** e sua metodologia citada. Severidade só aparece se a fonte a classifica; a aplicação não cria escala própria.
4. **Mostre** na página do fármaco e em uma tela de verificação de combinação, sempre com origem, tipo de evidência (teórica, in vitro, clínica) e referência.

## Regras (inegociáveis)

- A aplicação **nunca** declara uma combinação "segura" ou "sem interação". Ausência de registro aparece como "nenhuma interação registrada nas fontes importadas; isso não significa ausência de interação".
- Nenhum alerta é gerado a partir de relação molecular isolada (ex.: dois fármacos no mesmo receptor).
- Aviso visível de que a ferramenta é educacional e não substitui avaliação clínica.
- Sem recomendação de ajuste de dose.

## Pronto quando

- A tela de verificação mostra, para um par com interação documentada na fonte, tipo, evidência e referência; e para um par sem registro, a mensagem de ausência com o aviso.
- Testes garantem que nunca aparece a palavra ou o estado "seguro" e que a severidade só vem da fonte (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
