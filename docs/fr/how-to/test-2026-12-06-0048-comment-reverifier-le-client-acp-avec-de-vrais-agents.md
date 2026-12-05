# Comment revérifier le client ACP avec de vrais agents (guide de test, 2026-12-06 0048)

> **Modifié après le deuxième passage du propriétaire** (2026-12-06, #39) : `--cancel` se déclenche maintenant **300 ms** après le début de la réponse (Claude a écrit les 300 nombres en moins de deux secondes), et son prompt par défaut demande une longue histoire ; la ligne `[cancel]` dit *the answer has started streaming*. Les commandes ne changent pas.

Remplace la partie 1 du guide du 2026-12-05 23:24 (et le guide du 2026-12-05 20:36), après le premier passage du propriétaire : `mm` n'a pas d'option `-w` (elle appartient à `sbx env exec`), et Claude en mode `bypassPermissions` ne demande jamais de permission, donc le test d'annulation a besoin d'une longue réponse. Il s'applique à `main` après cette correction de #39 ; il n'est pas modifié ensuite.

`--workdir` est l'endroit où l'agent démarre dans son sandbox et le dossier de sa session : l'espace de travail de l'agent (`agents/<nom>/workspace` pour Claude, Codex et Antigravity ; le dossier lui-même pour mini-me).

## 1. Poignée de main et un tour

```bash
cargo run -p sidekicks-acp --example acp_check -- --workdir agents/claude/workspace agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- --workdir agents/mini-me agents/mini-me mm --acp
```

Attendu : `agent: AgentInfo { … }`, la réponse, `[turn ended] Ok(EndTurn)`, `[closed] Ok(())`. Pour mini-me, aussi une ligne `[permission]` s'il demande avant de lancer `ls` (elle est accordée).

## 2. Annuler

```bash
cargo run -p sidekicks-acp --example acp_check -- --cancel --workdir agents/claude/workspace agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- --cancel --workdir agents/mini-me agents/mini-me mm --acp
```

Le prompt demande 300 nombres puis `ls`. Attendu : les nombres qui défilent, puis `[cancel] sending session/cancel: …` — *the answer has streamed for two seconds* (Claude) ou *a permission is open* (un agent qui demande) — puis `[turn ended] Ok(Cancelled)`, et, après une permission, seulement ensuite `[permission] answered late…`.

## Quoi rapporter sur #39

Les lignes `agent:`, `[cancel]` et `[turn ended]` des quatre lancements, et toute erreur. `Ok(EndTurn)` après une ligne `[cancel]` veut dire que l'agent a ignoré l'annulation.
