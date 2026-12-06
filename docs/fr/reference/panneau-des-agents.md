# Référence : le panneau des agents

Le panneau Agents, dans le dock, liste les agents de la configuration avec leur avatar, leur état et leurs actions. Il n'y a pas de liste séparée de messages directs : une conversation directe avec un agent s'ouvre depuis ce panneau. Le code est dans `sidekicks-ui` (`sidekicks_ui::agents::AgentsPanel`).

## La liste

Le bouton en haut, `▾ Agents (3)`, replie la liste (`▸`) et la déplie ; les lecteurs d'écran entendent « Replier ou déplier la liste des agents » et si elle est dépliée. Les agents viennent dans l'ordre de la configuration. Sans aucun agent, le panneau dit « Aucun agent pour le moment. »

Chaque agent a une ligne :

| Partie | Ce qu'elle montre ou fait |
| --- | --- |
| Le point | L'état d'un coup d'œil : gris à l'arrêt, vert prêt, ambre en démarrage ou occupé, rouge en erreur. Décoratif. |
| L'avatar et le titre | Un clic ouvre la conversation directe avec l'agent (lecteurs d'écran : « Ouvrir la conversation avec Claude »). La ligne de la conversation affichée est mise en évidence. |
| L'état | `arrêté`, `démarre…`, `prêt`, `occupé` ou `erreur` ; pendant le démarrage, l'étape en cours : `se prépare…` (sa sandbox est examinée), `crée sa sandbox…`, puis `démarre…`. Un agent en marche dont la définition a changé dans la configuration ajoute `· à redémarrer pour appliquer les changements` (en anglais : `· restart to apply changes`) jusqu'à ce qu'il soit redémarré ou arrêté. |
| 📂 | Ouvre la vue de l'agent : son dossier et ses terminaux (« Ouvrir le dossier de Claude »). |
| ▶ | Démarre l'agent, quand il est arrêté ou en erreur (« Démarrer Claude »). |
| ↻ et ■ | Redémarrent ou arrêtent l'agent, quand il démarre, est prêt ou occupé (« Redémarrer Claude », « Arrêter Claude »). |
| L'erreur | Sous la ligne, dans l'état erreur : pourquoi l'agent a échoué ou n'est pas pris en charge, et quoi faire, le texte technique replié ([messages d'erreur](messages-d-erreur.md)). |

Les états et ce qui fait passer un agent de l'un à l'autre sont dans [états des agents](etats-des-agents.md).

La liste suit la configuration : chaque `config:changed` ([les événements](evenements.md)) la recharge, donc un agent ajouté au fichier apparaît (arrêté), un agent retiré disparaît, et un nouveau titre ou une nouvelle icône s'affiche aussitôt.

## Les avatars

| L'`icon` de l'agent | L'avatar |
| --- | --- |
| `logo:<nom>`, un logo livré avec Sidekicks (`claude`, `gemini`, `antigravity`, `openai`, `mistral`, `copilot`) | Le logo de la marque sur un disque, dessiné dans la couleur du texte du thème |
| Un emoji (`🤖`, `☕`, un drapeau…) | L'emoji tel quel |
| Une lettre ou un mot | Sa première lettre, en majuscule et sans accent, dans un cercle coloré |
| Rien, ou un logo inconnu | La première lettre du titre (puis du nom), dans un cercle coloré |

La couleur d'un cercle vient du nom de l'agent : elle reste la même d'un lancement à l'autre ; il y a cinq couleurs (`--zui-color-chart-1` à `-5` du thème, chacune lisible sous la lettre du cercle dans le schéma clair et le schéma sombre).

## Pour les développeurs

| Élément | Où | Rôle |
| --- | --- | --- |
| `AgentService::start`, `stop`, `restart` | `sidekicks_app::agents` | S'exécutent en arrière-plan ; le résultat arrive en `agent:state` (un démarrage qui échoue met l'agent dans l'état erreur). |
| `Agents::direct()` | `sidekicks_ui::agents` | L'agent dont la conversation directe a été demandée (un signal, posé par `open_direct`). La vue de conversation le lit, et appelle `close_direct()` quand elle affiche autre chose. |
| `Agents::agent_view()` | `sidekicks_ui::agents` | L'agent dont la vue a été demandée (📂), que la vue de l'agent lit et efface (`close_agent_view()`). |
| `Avatar::of(icon, title, name)` | `sidekicks_ui::agents` | L'avatar qu'un agent reçoit. |
| `Agents::is_outdated(name)` | `sidekicks_ui::agents` | Si l'agent est marqué « à redémarrer pour appliquer les changements » : posé par le `restartToApply` de `config:changed`, levé par son prochain état `starting`, `stopped` ou `error`. |
