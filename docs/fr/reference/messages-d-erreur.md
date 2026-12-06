# Référence : les messages d'erreur

Quand quelque chose échoue, Sidekicks dit ce qui ne va pas et quoi faire, dans la langue de l'interface, et garde le texte technique replié sous « Détails techniques » pour les curieux. Les erreurs des agents, d'ACP, de Docker Sandboxes (`sbx`) et de la configuration sont techniques ; un catalogue reconnaît celles qui sont connues. Une erreur inconnue est affichée telle quelle.

## Où les erreurs s'affichent

| Endroit | Ce qui est affiché | Pour un lecteur d'écran |
| --- | --- | --- |
| [Le panneau des agents](panneau-des-agents.md), sous un agent en état d'erreur | Pourquoi l'agent a échoué ou n'est pas pris en charge | Une alerte nommée « Erreur : <message> » |
| [La conversation](la-conversation.md), sous une réponse terminée sur une erreur | « La réponse s'est terminée sur une erreur. », puis l'erreur | Un groupe nommé « Erreur : <message> » (gardé dans l'historique, pas annoncé) |
| Le panneau Réglages, quand Enregistrer ou Ouvrir… échoue ([comment modifier la configuration](../how-to/modifier-ou-changer-la-configuration.md)) | Pourquoi le fichier n'a pas été écrit ou ouvert | Une alerte nommée « Erreur : <message> » |

Chacun affiche, dans l'ordre : le message (dans la couleur destructive), quoi faire, puis « Détails techniques », un repli qui s'ouvre d'un clic, avec Entrée ou Espace, et contient le texte propre de l'erreur. Une erreur inconnue n'affiche que son texte, sans repli.

Les problèmes de la configuration en cours de modification ne sont pas des erreurs de ce catalogue : chacun est déjà listé avec sa ligne et ce qu'il faut changer ([le fichier de configuration](configuration.md)). La barre d'état ne fait que compter les agents en erreur ; le panneau des journaux montre ce que les agents écrivent, au fur et à mesure.

## Le catalogue

`{nom}` est rempli avec la valeur lue dans l'erreur : le programme, la sandbox, le runtime, l'agent, la limite, les secondes, le fichier.

| Entrée | Quand | Message | Quoi faire |
| --- | --- | --- | --- |
| `SbxNotSignedIn` | `sbx` dit qu'il n'est pas connecté à Docker | Docker Sandboxes (sbx) a besoin que vous soyez connecté à Docker. | Dans un terminal, lancez sbx login (un compte Docker gratuit suffit), puis redémarrez l'agent. |
| `SbxMissing` | le programme `sbx` ne peut pas être démarré | Sidekicks ne peut pas lancer Docker Sandboxes (sbx) : il n'est pas installé, ou pas là où Sidekicks le cherche. | Installez Docker Sandboxes, vérifiez que sbx fonctionne dans un terminal, puis redémarrez l'agent. |
| `SandboxMissing` | `sbx` dit `sandbox "<nom>" not found` (ou `does not exist`, `no such sandbox`) | La sandbox sbx {sandbox} n'existe pas. | Créez-la avec sbx env create dans le dossier de l'agent, ou corrigez la commande de l'agent dans les Réglages. |
| `UnsupportedRuntime` | le runtime de l'agent est `local` (ou absent) ou `container` | Cet agent utilise le runtime {runtime}, que Sidekicks ne lance pas : seuls les agents dans des sandboxes Docker sont pris en charge. | Décrivez l'agent avec un sbxenv.yaml et mettez runtime: type: sbx dans les Réglages. Son entrée est gardée telle quelle en attendant. |
| `ProgramNotFound` | le programme de l'agent n'existe pas (`No such file`, `not found`) | Le programme {program} est introuvable. | Installez-le, ou écrivez son chemin complet dans la commande de l'agent dans les Réglages, puis redémarrez l'agent. |
| `ProgramNotExecutable` | le programme de l'agent n'est pas exécutable (`Permission denied`) | Le programme {program} ne peut pas être lancé : il n'est pas exécutable. | Dans un terminal, lancez chmod +x dessus, puis redémarrez l'agent. |
| `StartFailed` | le programme de l'agent n'a pas pu démarrer, pour une autre raison | Sidekicks n'a pas pu démarrer le programme {program}. | Vérifiez qu'il est installé et qu'il démarre dans un terminal, puis redémarrez l'agent ; les détails techniques en disent plus. |
| `NoAnswer` | l'agent n'a pas fini de démarrer dans le délai `START_TIMEOUT` | L'agent n'a pas répondu dans les {seconds} secondes après son démarrage. | Vérifiez que sa sandbox existe et que son programme parle ACP (son journal, dans le panneau Journaux, en dit plus), puis redémarrez-le. |
| `ProtocolRefused` | l'agent répond une autre version d'ACP que 1 | Cet agent parle une version de l'Agent Client Protocol que Sidekicks ne connaît pas. | Mettez à jour l'agent ou Sidekicks, et vérifiez que la commande de l'agent le démarre en mode ACP. |
| `AuthRequired` | l'agent répond `Authentication required` | L'agent n'est pas connecté : il n'a pas de clé d'API, et personne ne s'est encore connecté avec un compte. | Donnez-lui sa clé comme secret de sa sandbox (sbx secret set), ou connectez-vous dans sa sandbox, puis redémarrez-le. |
| `Unreachable` | `connection refused`, `ECONNREFUSED`, `could not connect`, ou une erreur d'agent qui désigne la politique réseau de la sandbox | L'agent n'arrive pas à joindre un service dont il a besoin, comme son serveur de modèles. | Vérifiez que le service tourne ; depuis une sandbox, sbx policy log montre si sa politique réseau le bloque. Puis réessayez. |
| `AgentStopped` | le processus de l'agent s'est terminé tout seul (un plantage, un arrêt venu de l'extérieur) | L'agent s'est arrêté de façon inattendue. | Son journal, dans le panneau Journaux, en donne la raison. Redémarrez-le depuis le panneau Agents. |
| `AgentReported` | l'agent a répondu à une demande par une erreur à lui | L'agent n'a pas pu faire ce qui était demandé. | Réessayez, peut-être en d'autres mots ; les détails techniques donnent le message de l'agent. |
| `StoppedWhileStarting` | l'agent a été arrêté pendant son démarrage | L'agent a été arrêté pendant son démarrage. | Redémarrez-le si vous en avez encore besoin. |
| `UnknownAgent` | aucun agent de la configuration ne porte ce nom | L'agent {agent} n'est pas dans la configuration. | Ajoutez-le de nouveau dans les Réglages, ou parlez à un autre agent. |
| `LimitReached` | `limits.maxRunningAgents` agents tournent et tous sont occupés | Déjà {limit} agents travaillent, le maximum autorisé en même temps. | Attendez qu'un agent ait fini, arrêtez-en un dans le panneau Agents, ou augmentez limits.maxRunningAgents dans les Réglages. |
| `ShuttingDown` | Sidekicks se ferme | Sidekicks se ferme : plus aucun agent n'est démarré. | Rouvrez Sidekicks pour continuer. |
| `ConfigInvalid` | la configuration contient des erreurs (Enregistrer, ajout ou retrait d'un agent) | La configuration contient des erreurs : Sidekicks ne l'a pas écrite. | Corrigez les problèmes listés, chacun dit quoi changer sur sa ligne, puis réessayez. |
| `ConfigUnreadable` | un fichier de configuration ne peut pas être lu (Ouvrir…) | Sidekicks ne peut pas lire le fichier de configuration {file}. | Vérifiez que le fichier existe et que vous pouvez le lire, ou ouvrez une autre configuration. |
| `ConfigUnwritable` | le fichier de configuration ne peut pas être écrit (Enregistrer) | Sidekicks ne peut pas écrire le fichier de configuration {file}. | Vérifiez que son dossier existe et que vous pouvez y écrire (le fichier est peut-être en lecture seule), puis enregistrez de nouveau. |
| `Unknown` | tout le reste | le texte propre de l'erreur, tel quel | — |

Les règles sont essayées dans cet ordre ; la première qui reconnaît l'erreur l'emporte, si bien qu'un agent arrêté parce que sa sandbox n'existe pas est `SandboxMissing`, pas `AgentStopped`.

## Pour les développeurs

| Élément | Où | Rôle |
| --- | --- | --- |
| `ErrorKind` | `sidekicks_app::errors` | Les entrées du catalogue, et les noms de leurs valeurs (`variables()`). |
| `Explanation` | `sidekicks_app::errors` | Une entrée, ses valeurs et le texte technique (`detail()`). `Explanation::from(&error)` pour une `AgentError`, une `ManagerError`, une `ConfigError` ou une `EditError`. |
| `explain(text)` | `sidekicks_app::errors` | Reconnaît une erreur à son texte (l'état d'erreur d'un agent, l'erreur d'un tour) ; `ErrorKind::Unknown` sinon. |
| `texts(kind)`, `message`, `action` | `sidekicks_ui::errors` | Le message et l'action d'une entrée, dans une langue (clés `Text::Error…` de la [langue de l'interface](langue-de-l-interface.md)). |
| `ErrorText(error, alert)` | `sidekicks_ui::errors` | Le composant : `error` est un `Signal<Option<Explanation>>` (rien n'est affiché tant qu'il vaut `None`) ; `alert` en fait une alerte plutôt qu'un groupe. |

Ajouter une entrée : une variante de `ErrorKind` (avec ses valeurs dans `variables()`), une règle dans `sidekicks-app/src/errors/rules.rs` (ou un cas des conversions typées), ses deux textes `Error<Entrée>` et `Error<Entrée>Action` dans les deux langues, son cas dans `texts`, un test dans `crates/sidekicks-app/tests/errors.rs`, et une ligne dans cette page et sa jumelle anglaise. Le test de `sidekicks_ui::errors` échoue quand un texte utilise une valeur que son entrée n'a pas.
