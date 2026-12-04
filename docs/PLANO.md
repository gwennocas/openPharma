# Plano do openPharma

Cada tarefa vive em `docs/tasks/TXX-*.md`. Em cada sessão, leia este índice e só os arquivos das tarefas pedidas.

## Como pedir uma sessão

```
Leia AGENTS.md e docs/STATUS.md. Execute as tarefas T03 e T04 do docs/PLANO.md
(detalhes em docs/tasks/). Leia só os arquivos dessas tarefas. Pare ao terminar.
```

Tarefas marcadas com (H) são pesadas: faça uma por sessão.
Se uma tarefa ficar pela metade, a próxima sessão começa pedindo para terminá-la, com o `docs/STATUS.md` como ponto de partida.

## Fase 0: fundação

| Tarefa | O que é | Depende de |
|---|---|---|
| T01 | Reconhecimento e spike do shell (Tauri, Mol*, RDKit.js) | nada |
| T02 | Licenças das fontes (ChEMBL, BindingDB, IUPHAR) | nada |
| T03 | Modelo de dados v0 e banco local | T01, T02 |
| T04 | Conversões de unidade e métricas | T03 |

## Fase 1: dados reais

| Tarefa | O que é | Depende de |
|---|---|---|
| T05 (H) | Importador ChEMBL (subconjunto) | T03, T04 |
| T06 | Importador IUPHAR (alvos e nomenclatura) | T03 |
| T07 (H) | Importador BindingDB | T03, T04 |
| T08 (H) | Reconciliação de entidades e relações entre compostos | T05, T06 |
| T09 | Comando único de importação, snapshots e relatório de qualidade | T05 a T08 |

## Fase 2: o app básico

| Tarefa | O que é | Depende de |
|---|---|---|
| T10 | Camada de acesso: busca | T09 |
| T11 | Camada de acesso: fármaco e alvo | T10 |
| T12 | Shell da interface: tema, teclado, i18n, componentes base | T01 |
| T13 | Busca universal e página de fármaco | T11, T12 |
| T14 | Página de alvo e navegação entre fármacos e alvos | T13 |

**Checkpoint depois da T14:** primeiro app utilizável. Pare e use de verdade antes de seguir.

## Fase 3: farmacodinâmica

| Tarefa | O que é | Depende de |
|---|---|---|
| T15 | Visualização de afinidades e divergências entre estudos | T14 |
| T16 (H) | Comparador farmacológico | T15 |

## Fase 4: estruturas

| Tarefa | O que é | Depende de |
|---|---|---|
| T17 | Estruturas 2D e 3D, metadados do PDB | T14 |
| T18 (H) | Complexos proteína-ligante e sítios de ligação | T17 |

## Fase 5: grafo

| Tarefa | O que é | Depende de |
|---|---|---|
| T19 | Modelo de relações e consultas de vizinhança | T14 |
| T20 (H) | Grafo interativo | T19 |

## Fase 6: conteúdo adicional

| Tarefa | O que é | Depende de |
|---|---|---|
| T21 | Farmacocinética | T14 |
| T22 (H) | Interações medicamentosas | T21 |
| T23 | Vias de sinalização | T14 |
| T24 | Explorador de literatura | T14 |
| T25 | Busca avançada (subestrutura e propriedades) | T17 |

## Fase 7: entrega

| Tarefa | O que é | Depende de |
|---|---|---|
| T26 | Empacotamento, CI e atualização de dados | todas as anteriores desejadas |
| T27 | Auditoria científica final e documentação | T26 |

## Sugestão de sessões (2 por vez)

S1: T01 + T02 · S2: T03 + T04 · S3: T05 · S4: T06 + T07 · S5: T08 · S6: T09 + T10 · S7: T11 + T12 · S8: T13 + T14 (checkpoint) · S9: T15 · S10: T16 · S11: T17 + T19 · S12: T18 · S13: T20 · S14: T21 · S15: T22 · S16: T23 + T24 · S17: T25 + T26 · S18: T27

## Ideias futuras (sem tarefa ainda)

Site reaproveitando o núcleo em Rust, API pública, exportação de dados em formatos abertos, simulações educacionais de farmacocinética, curvas de ocupação de receptores, farmacogenômica, relações estrutura-atividade, anotações pessoais e coleções de estudos, instâncias self-hosted.
