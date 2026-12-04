# T23: vias de sinalização

Escopo: exploração de vias intracelulares ligadas aos alvos já importados.

## O que fazer

1. **Fontes primeiro**: escreva `docs/sources/signaling.md` avaliando Reactome (licença e formato), IUPHAR/BPS (acoplamento a proteínas G e vias de transdução por receptor) e outras abertas. Use só o que a licença permitir.
2. **Modele** vias e eventos (acoplamento Gs, Gi/o, Gq/11, adenilato ciclase, AMPc, PKA, PLC, IP3, DAG, cálcio, beta-arrestina, dessensibilização), ligados aos receptores do banco, com fonte e referência.
3. **Mostre** na página do alvo e em uma visão de via: como o ligante, via receptor, leva a eventos celulares, com a origem do dado em cada passo.
4. Diferenças por tecido, ligante ou contexto experimental ficam explícitas quando a fonte as traz (ex.: agonismo viesado), e são marcadas como ausentes quando a fonte não traz. Nada de simplificar "H1 faz isso" quando a fonte descreve contexto.

## Pronto quando

- A página de H1 (ou outro GPCR do subconjunto) mostra o acoplamento a proteína G e a via principal, com fonte e referência em cada passo.
- Testes de importação e de reconciliação com os alvos existentes (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
