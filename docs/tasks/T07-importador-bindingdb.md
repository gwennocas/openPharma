# T07 (H): importador BindingDB

Escopo: só o importador BindingDB e seus testes. Sem telas.

## O que fazer

Importe do BindingDB (respeitando `docs/sources/bindingdb.md`) as observações de afinidade para os mesmos fármacos e alvos do subconjunto inicial.

- Cada observação mantém a proveniência do BindingDB (ID da medida, versão do snapshot, referência).
- Muitas medidas do BindingDB vêm da mesma publicação que já está no ChEMBL. **Não funda** as observações entre fontes. Em vez disso, ligue-as: quando DOI/PMID e par composto-alvo coincidirem, registre uma relação "possível mesma medida" entre as observações, para que a interface possa avisar e para que nenhuma análise conte a mesma evidência duas vezes sem saber.
- Preserve valor, unidade, qualificador e métrica originais. Condições de ensaio (pH, temperatura, método) entram quando existirem.

## Testes

Idempotência, preservação de qualificadores, ligação de possíveis duplicatas entre fontes (com caso positivo e negativo), registro malformado.

## Pronto quando

- Comando documentado importa o subconjunto sobre o banco existente.
- Consulta SQL lista, para um par fármaco-alvo, observações das duas fontes e as relações de possível duplicata.
- Os testes passam (mostre a saída).
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
