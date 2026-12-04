# T04: conversões de unidade e métricas

Escopo: um crate Rust de unidades e métricas, com testes. Sem importador, sem telas.

## O que fazer

- Conversões entre unidades de concentração (M, mM, µM, nM, pM etc.) e para pX (pKi, pKd, pIC50, pEC50), sempre preservando o valor original.
- Representação de qualificadores (`<`, `>`, `~`, `=`, intervalo) que sobrevive às conversões. `< 10 nM` convertido continua sendo um limite, nunca vira valor exato.
- Tipo de métrica explícito (Ki, Kd, IC50, EC50, AC50, Emax, constantes de associação e dissociação). Não existe conversão entre Ki, Kd, IC50 e EC50: o código não deve oferecer essa operação.
- Unidades desconhecidas ou ambíguas retornam erro explícito, não um palpite.
- Documente as fórmulas em `docs/units.md`.

## Testes

Unitários com valores de referência calculados à mão, e testes baseados em propriedades (ida e volta, monotonicidade, preservação de qualificador, rejeição de unidade inválida).

## Pronto quando

- Os testes passam (mostre a saída).
- `docs/units.md` descreve cada conversão e cada recusa deliberada.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
