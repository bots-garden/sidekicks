# Comment vérifier le client ACP avec de vrais agents (guide de test, 2026-12-05 2036)

> **Remplacé en partie** (2026-12-06) : les commandes des vrais agents sont dans [le guide du 2026-12-06](./test-2026-12-06-0048-comment-reverifier-le-client-acp-avec-de-vrais-agents.md) — `mm` n'a pas d'option `-w`, et Claude ne demande jamais de permission.

Ce guide s'adresse au propriétaire, sur le Mac, avec les agents de démonstration de `agents/`. Il vérifie les deux critères du ticket #39 que le faux agent ne peut pas vérifier : la poignée de main avec un vrai agent (dont `mm`), et une demande de permission répondue en retard pendant que `session/cancel` termine le tour. Il s'applique à `main` après la fusion de #39 ; il n'est pas modifié ensuite.

## Avant de commencer

- Les sandboxes existent : `sbx env create --force agents/<nom>` pour chaque agent vérifié.
- Pour mini-me, la règle de pare-feu de son serveur de modèle : `sbx policy allow network --sandbox developer-sbx localhost:9931`.

## 1. Poignée de main et un tour

```bash
cargo run -p sidekicks-acp --example acp_check -- agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- agents/mini-me mm --acp -w "$PWD/agents/mini-me"
```

Vous devez voir `agent: AgentInfo { name: …, version: …, … }`, la réponse qui arrive au fil de l'eau, une ligne `[permission]` quand l'agent demande à lancer `ls` (elle est accordée), puis `[turn ended] Ok(EndTurn)` et `[closed] Ok(())`.

## 2. Annuler pendant qu'une permission est ouverte

```bash
cargo run -p sidekicks-acp --example acp_check -- --cancel agents/claude claude-agent-acp
```

Ordre attendu : `[permission] …`, `[cancel] sending session/cancel while the permission is open`, `[turn ended] Ok(Cancelled)`, et seulement ensuite `[permission] answered late (the turn should be over)`. Une ligne `[turn ended]` qui arrive après `answered late` veut dire que l'annulation n'est pas passée : signalez-le sur #39.

## Quoi rapporter sur #39

Pour chaque agent : la ligne `agent:`, la ligne `[turn ended]` de chaque lancement, et tout texte `[stderr]` ou d'erreur. Pour un agent qui ne demande jamais de permission pour `ls` (il le lance sans demander) : mettez dans `PROMPT` une demande qui en exige une, ou signalez-le.
