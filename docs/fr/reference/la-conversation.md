# Référence : la conversation

Le centre de la fenêtre quand une conversation est ouverte : ses messages, les cartes de permission, la ligne qui dit qui répond, la jauge du contexte, le bandeau d'un agent qui tourne en rond, et la zone de saisie. Les décisions sont l'ADR 0008 ; le code est `sidekicks_ui::conversation` (la vue) et `sidekicks_app::conversation` (les services qu'elle appelle). Référence Go : `ConversationPanel.svelte`, `Composer.svelte`, `MessageView.svelte`, `PermissionCard.svelte`.

## Ce qui est affiché

| Élément | Ce qu'il montre |
| --- | --- |
| Un message | Son auteur (« Vous », ou le nom de l'agent), une note à côté, ses parties dans l'ordre, les cartes des permissions que son agent a demandées en l'écrivant ([plus bas](#les-cartes-de-permission)), puis comment il s'est terminé. |
| La note | « en attente » pour un message de la personne qui attend dans la file ; pendant qu'une réponse s'écrit, ce qu'elle fait : « réfléchit… » (pas encore de mots, raisonnement, ou entre deux outils), « utilise un outil… », « écrit… ». |
| Les parties | Le texte ; le raisonnement de l'agent, replié sous « Réflexion » ; un appel d'outil sous forme de carte ([plus bas](#les-cartes-des-appels-doutil)) ; un plan, une étape par ligne (✓ fait, ⏵ en cours, ○ à faire). |
| La ligne de fin | « Réponse arrêtée. », « Réponse coupée : l'agent a atteint sa limite de longueur. », « Réponse coupée : l'agent a atteint son nombre maximal d'étapes. », « L'agent a refusé de répondre. », « La réponse s'est terminée sur une erreur. » suivi de l'erreur en mots simples, de quoi faire et du texte technique replié ([messages d'erreur](messages-d-erreur.md)), ou, sous un message de la personne abandonné par Arrêter, « Message non envoyé (réponse arrêtée). ». Rien pour une réponse simplement terminée. |
| La ligne du tour | « alice répond… · 2 en attente » avec une roue, pendant un tour ; annoncée comme un statut. |
| La jauge du contexte | À droite de la ligne du tour : « contexte : 27 % (53k / 200k) » et une barre, la part de la fenêtre de contexte de l'agent (sa mémoire de conversation) déjà utilisée, puis les jetons utilisés et la taille de la fenêtre (`k` milliers, `M` millions). C'est la jauge de l'agent qui répond, ou de l'agent de la conversation entre deux réponses ; elle suit chaque `usage:changed` de cet agent dans ce canal. Cachée tant que l'agent n'a pas indiqué son usage, et chaque fois que la taille qu'il indique vaut 0 (inconnue). Pour un lecteur d'écran, c'est un indicateur de progression nommé « Contexte de alice », dont la valeur est le même texte et la description « Part de la mémoire de conversation de l'agent déjà utilisée ». |
| Le bandeau « tourne en rond » | « alice tourne en rond : 3 outils ont échoué d'affilée. » avec un bouton « ■ Arrêter alice », tant que la réponse en cours se termine par 3 appels d'outil échoués d'affilée ou plus ; annoncé comme une alerte. |
| La conversation vide | « Écrivez votre premier message à alice. » |

## Les cartes des appels d'outil

Chaque appel d'outil d'une réponse est une carte, créée quand l'agent annonce l'appel et modifiée sur place par chacune de ses mises à jour (la même carte, jamais une nouvelle ligne). Référence Go : `ToolCallCard.svelte`, `tools.ts`.

| Partie de la carte | Ce qu'elle montre |
| --- | --- |
| L'en-tête | Une marque et l'état (○ en attente, ⏵ en cours, ✓ terminé, ✕ échoué), le genre (Lecture, Modification, Suppression, Déplacement, Recherche, Commande, Réflexion, Web, Mode, Outil) et le titre donné par l'agent ; sans titre, l'entrée, sinon le premier fichier. En attente et en cours sont dans la couleur d'avertissement, terminé dans la couleur de réussite ; un appel échoué a son état et sa bordure dans la couleur destructive. |
| Entrée | Ce qui a été donné à l'outil, tel qu'une personne le lit : la commande, le fichier, l'adresse ou la requête trouvés dans l'entrée de l'outil (`command`, `cmd`, `path`, `file_path`, `file`, `url`, `query`, `pattern`, `prompt` ; une commande donnée comme une liste de mots est jointe par des espaces), sinon l'entrée entière en JSON indenté. |
| Modification — *fichier* / Nouveau fichier — *fichier* | Une par diff de l'appel : les lignes du fichier, les lignes retirées marquées `-` sur une teinte destructive, les lignes ajoutées marquées `+` sur une teinte de réussite, les lignes inchangées marquées d'une espace. Trois lignes inchangées sont gardées autour de chaque modification ; une suite plus longue est remplacée par « ⋯ 12 lignes inchangées ». Le moins de lignes possible sont marquées modifiées (plus longue sous-suite commune) jusqu'à 4 000 000 de cases (lignes avant × lignes après, une fois mises de côté les lignes communes au début et à la fin) ; au-delà, le milieu est montré retiré puis ajouté. Au plus 300 lignes d'un diff sont montrées, puis « … N lignes de plus non affichées ». |
| Sortie | Ce que l'outil a rendu : le texte de son contenu, sinon sa sortie brute (une chaîne telle quelle, tout le reste en JSON indenté). Au plus 200 lignes et 20 000 caractères sont montrés, puis « … N lignes de plus non affichées ». |

L'en-tête est le bouton d'un volet dépliable : un clic, Entrée ou Espace replie et déplie les détails. **Une carte commence dépliée, et repliée quand sa sortie est longue : plus de 20 lignes ou plus de 2 000 caractères** (`FOLD_AFTER_LINES`, `FOLD_AFTER_CHARS`). La règle est appliquée de nouveau à mesure que la sortie grandit, jusqu'à ce que la personne replie ou déplie la carte : elle reste ensuite comme elle l'a laissée. Les détails repliés ne sont pas construits du tout. Pour un lecteur d'écran, l'en-tête est un bouton nommé « Commande : Run the tests — terminé » (genre, titre, état), avec son état déplié ; la marque d'état lui est cachée. Les couleurs viennent uniquement des jetons du thème.

Ce que l'agent envoie devient la carte par `sidekicks-acp` : chaque `tool_call` et `tool_call_update` porte le genre, l'état, l'entrée (`rawInput`), la sortie (blocs de contenu texte, sinon `rawOutput`), les emplacements et les diffs (`ToolCallContent::Diff` : chemin, ancien texte, nouveau texte ; sans ancien texte, c'est un nouveau fichier). Une mise à jour ne remplace que ce qu'elle donne : le contenu qu'elle porte remplace la sortie et les diffs en entier, comme le dit le protocole. Le contenu de terminal (`ToolCallContent::Terminal`) n'est pas encore montré.

## Les cartes de permission

Quand un agent demande s'il peut lancer un appel d'outil, une carte apparaît sous la réponse qu'il est en train d'écrire (une demande qui ne va sous aucun message affiché est à la fin de la liste). Elle demande avec des mots simples ; les raisons sont dans [l'explication](../explanation/permissions.md). Référence Go : `PermissionCard.svelte`, `tools.ts`.

| Partie de la carte | Ce qu'elle montre |
| --- | --- |
| La phrase | Ce que l'agent veut faire, d'après le genre de l'appel : « alice veut exécuter une commande », « … lire un fichier », « … modifier un fichier », « … supprimer un fichier », « … déplacer ou renommer un fichier », « … chercher dans les fichiers », « … consulter une page sur internet », « … réfléchir avec un outil », « … changer sa façon de travailler », sinon « … utiliser un outil ». |
| Le détail | La seule chose à vérifier : ce que l'appel a reçu, tel qu'une personne le lit (la commande, le fichier, l'adresse, la recherche : la même lecture que l'entrée d'une carte d'appel d'outil), sinon le premier fichier qu'il touche, sinon le titre de l'agent. |
| L'avertissement | « ⚠ Action peut-être irréversible : vérifiez avant d'autoriser. » pour une suppression, et pour une commande dont le programme (au début, ou après `;`, `&`, `|` ou `(`, éventuellement sous `sudo`) est `rm`, `rmdir`, `mv`, `dd`, `mkfs`, `shred`, `truncate`, `chmod`, `chown` ou `git reset/clean/push`, ou qui écrase un fichier avec `>` (`2>&1`, `2>` et `&>` ne comptent pas). La liste est courte exprès. |
| L'insistance | « alice insiste après 2 refus. Vous pouvez l'arrêter. » quand l'agent redemande après deux refus dans le tour (`propose_stop()`). |
| Les réponses | Un bouton par option que l'agent propose, avec les mots de Sidekicks, quel que soit le nom que lui donne l'agent (son propre libellé est la description accessible du bouton) : « Autoriser une fois » (le plus marqué), « Toujours autoriser dans cette session », « Refuser pour cette session » (`reject_always`), « Refuser juste cette fois » (`reject_once`), dans cet ordre. Le refus simple est « Refuser pour cette session » quand l'agent le propose, plus marqué que « Refuser juste cette fois » ; sinon, « Refuser juste cette fois » est le refus simple. |
| Arrêter | « ■ Arrêter alice », au bout de la rangée : arrête la réponse (comme l'Arrêter de la zone de saisie) et annule la demande. Discret tant que l'agent n'insiste pas, puis dans la couleur destructive. |
| Le résultat | Une fois la réponse donnée, les boutons disparaissent et la carte dit comment elle s'est terminée : « Autorisé une fois. », « Autorisé pour cette session. », « Refusé cette fois. », « Refusé pour cette session. », ou « Sans réponse : la réponse a été arrêtée. » quand Arrêter est passé avant. |
| Détails techniques | Replié : le titre de l'agent et l'entrée brute (JSON) de l'appel. |

Une demande reçoit une seule réponse : elle va à l'agent par le service (`answer_permission`), et un second clic, ou un clic après Arrêter, est refusé sans effet. Une carte en attente a une bordure dans la couleur d'avertissement ; une carte terminée a la bordure ordinaire, son résultat dans la couleur de succès (autorisé), la couleur destructive (refusé) ou atténué (sans réponse). Pour un lecteur d'écran, une carte en attente est une alerte nommée « Demande de permission : alice veut exécuter une commande », et un groupe une fois terminée ; son résultat est annoncé poliment ; chaque bouton est nommé par ses mots et atteignable avec Tab, et Entrée ou Espace l'actionne. Une vue ouverte pendant qu'une demande attend montre sa carte (`permissions(channel)`).

## Le Markdown des réponses

Le texte d'un agent est du Markdown, dessiné au fil de l'eau (`sidekicks_ui::markdown`, construit sur `pulldown-cmark` : zgui n'a pas de composant Markdown, ADR 0002 décision 3). Le texte de la personne est affiché tel qu'écrit.

| Markdown | Dessiné comme |
| --- | --- |
| Titres, paragraphes, **gras**, *italique*, ~~barré~~, `code` | CommonMark. |
| Listes, listes numérotées, listes de tâches (`- [x]`) | Puces ou numéros ; ☑ et ☐ pour les tâches. |
| Tableaux | Une grille avec une ligne d'en-tête ; un tableau large défile de côté. |
| Citations, filets | Une barre à gauche ; une ligne. |
| Blocs de code | Un cadre avec le langage au-dessus du code, en police à chasse fixe, lignes conservées (une longue ligne défile de côté). Une clôture pas encore fermée, pendant que la réponse s'écrit, est déjà un bloc de code, jusqu'à la fin du texte. |
| Couleurs du code | Go, Bash (`sh`, `shell`, `zsh`), YAML (`yml`), JSON, TypeScript (`ts`), JavaScript (`js`), Python (`py`), Rust (`rs`), Markdown (`md`) et TOML sont colorés, en clair et en sombre, avec les couleurs du thème : mots-clés, chaînes, commentaires (en italique), nombres et constantes, fonctions, types, propriétés. Les grammaires sont dans l'application : rien n'est téléchargé. Un bloc est d'abord en texte simple et se colore une fois sa clôture fermée et sa grammaire prête (coloration faite hors du fil de l'interface avec tree-sitter) ; un bloc encore en cours d'écriture, ou dans un autre langage, reste en texte simple. |
| HTML brut (`<b>`, `<script>`…) | Affiché comme du texte, jamais interprété. |
| Liens | Soulignés ; un clic, ou Entrée, le suit : un site (`https:`, `http:`, `mailto:`) s'ouvre dans le navigateur du système ; un fichier de l'agent (un chemin, relatif ou absolu, ou une URL `file:`) est pour le panneau à côté de la conversation, qui arrive avec #81 (rien ne se passe d'ici là) ; un titre du texte (`#…`) et les autres schémas ne font rien. |

Le texte est relu quand il change, au plus une fois par image ; les blocs déjà écrits gardent leurs éléments, et seul le bloc en cours d'écriture est reconstruit. Mesuré dans le sandbox (Linux arm64, compilation release, 2026-12-06) avec la réponse de démonstration répétée quatre fois (2 784 octets, 928 fragments) à 500 fragments par seconde, une image tous les 1/60 s : 116 images, moyenne 0,10 ms, p99 0,23 ms, max 0,24 ms par image pour l'analyse, la reconstruction du bloc et le vidage (la mise en page et le dessin ne sont pas dans le kit de test sans écran ; la vérification sur le Mac les couvre). Pour relancer : `cargo test -p sidekicks-ui --release --test markdown -- --ignored --nocapture`.

## La zone de saisie

| Touche ou bouton | Effet |
| --- | --- |
| Entrée, ou Envoyer | Envoie le texte (sans les espaces autour ; un texte vide n'est pas envoyé) et vide la zone, qui reprend sa hauteur de départ. |
| Maj+Entrée | Commence une nouvelle ligne. |
| ↑ avec le curseur sur la première ligne | Ramène le message précédent envoyé dans ce canal (le texte en cours est gardé). |
| ↓ avec le curseur sur la dernière ligne | Revient en avant, jusqu'au texte qui était en cours ; rien quand il est déjà affiché. |
| ■ Arrêter | Affiché pendant qu'une réponse s'écrit : l'arrête, et abandonne les messages en attente. |

La zone grandit avec son texte, d'environ deux lignes jusqu'au tiers de la fenêtre, puis défile. Un message envoyé pendant une réponse n'est pas refusé : il attend, et reçoit sa réponse à la fin du tour (un tour à la fois par canal).

## Suivre la réponse

La liste reste en bas pendant qu'une réponse arrive. Remonter arrête ce suivi, pour que ce qu'on lit reste en place ; revenir en bas (à 64 pixels près) le reprend. Un contenu qui grandit sous une liste immobile ne l'arrête jamais.

## Vitesse

La vue écoute les événements du canal par le pont du bus (`drain_events`), qui fusionne tout ce qui est arrivé entre deux images : 500 fragments d'une réponse entre deux images font un seul changement d'un seul texte à l'écran (`tests/conversation.rs`, `a_stream_of_500_chunks_between_two_frames_is_one_update`). Chaque message a son propre signal : un fragment ne réveille que son message.

## Services et événements

| Appel (`Conversations`) | Effet |
| --- | --- |
| `send(channel, text)` | L'agent répond tout de suite, ou après le tour en cours. |
| `stop(channel)` | La réponse se termine comme annulée ; les messages en attente sont marqués non envoyés ; les demandes de permission en attente sont annulées. |
| `prompts(channel)` | Les messages de la personne dans le canal, du plus ancien au plus récent, sans répétition consécutive : ce que ↑ ramène. |
| `answer_permission(id, option)` | Donne le choix de la personne à l'agent ; refusé (`NotPending`) quand la demande n'attend plus, (`UnknownOption`) quand elle ne propose pas l'option. |
| `permissions(channel)` | Les demandes de permission du canal qui attendent encore, de la plus ancienne à la plus récente : les cartes d'une vue ouverte tard. |

La vue apprend ensuite tout par `message:updated`, `message:delta`, `turn:changed`, `usage:changed`, `permission:requested` et `permission:resolved` (voir [les événements](evenements.md)).

## Ce qui est branché aujourd'hui

Tant que les canaux ne joignent pas de vrais agents (#68), la seule implémentation est `ScriptedConversations` : un agent par canal, la file et l'arrêt de l'ADR 0008, la réponse écrite par un script, qui peut demander des permissions (`Turn::ask`). Les tests de la vue l'utilisent, de même que l'agent de démonstration : `SIDEKICKS_DEMO=1 cargo run` ouvre une conversation avec un agent nommé `demo` qui envoie une réponse Markdown fixe à 500 fragments par seconde et indique un usage du contexte qui grandit à chaque réponse (18 000 jetons sur 200 000, puis 12 000 de plus à chaque fois) ; avant son texte, chaque réponse modifie `notes.md` (une carte avec un diff) et demande la permission de lancer les tests (une carte de permission avec les quatre réponses) ; autorisé, il les lance (une carte dont les 40 lignes de sortie commencent repliées) ; refusé, la carte des tests échoue et la réponse commence par « I did not run the tests, as you asked. » ; « Toujours autoriser » et « Refuser pour cette session » sont retenus jusqu'à ce que l'application quitte, il ne demande donc plus ; Arrêter pendant qu'il demande termine la réponse ; un message qui contient `loop` lui fait appeler un outil qui échoue sans cesse, jusqu'à Arrêter.
