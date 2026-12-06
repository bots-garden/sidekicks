# Référence : la conversation

Le centre de la fenêtre quand une conversation est ouverte : ses messages, la ligne qui dit qui répond, la jauge du contexte, le bandeau d'un agent qui tourne en rond, et la zone de saisie. Les décisions sont l'ADR 0008 ; le code est `sidekicks_ui::conversation` (la vue) et `sidekicks_app::conversation` (les services qu'elle appelle). Référence Go : `ConversationPanel.svelte`, `Composer.svelte`, `MessageView.svelte`.

## Ce qui est affiché

| Élément | Ce qu'il montre |
| --- | --- |
| Un message | Son auteur (« Vous », ou le nom de l'agent), une note à côté, ses parties dans l'ordre, puis comment il s'est terminé. |
| La note | « en attente » pour un message de la personne qui attend dans la file ; pendant qu'une réponse s'écrit, ce qu'elle fait : « réfléchit… » (pas encore de mots, raisonnement, ou entre deux outils), « utilise un outil… », « écrit… ». |
| Les parties | Le texte ; le raisonnement de l'agent, replié sous « Réflexion » ; un appel d'outil sous forme de carte ([plus bas](#les-cartes-des-appels-doutil)) ; un plan, une étape par ligne (✓ fait, ⏵ en cours, ○ à faire). |
| La ligne de fin | « Réponse arrêtée. », « Réponse coupée : l'agent a atteint sa limite de longueur. », « Réponse coupée : l'agent a atteint son nombre maximal d'étapes. », « L'agent a refusé de répondre. », « La réponse s'est terminée sur une erreur : … » (les mots de l'agent), ou, sous un message de la personne abandonné par Arrêter, « Message non envoyé (réponse arrêtée). ». Rien pour une réponse simplement terminée. |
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
| `stop(channel)` | La réponse se termine comme annulée ; les messages en attente sont marqués non envoyés. |
| `prompts(channel)` | Les messages de la personne dans le canal, du plus ancien au plus récent, sans répétition consécutive : ce que ↑ ramène. |

La vue apprend ensuite tout par `message:updated`, `message:delta`, `turn:changed` et `usage:changed` (voir [les événements](evenements.md)).

## Ce qui est branché aujourd'hui

Tant que les canaux ne joignent pas de vrais agents (#68), la seule implémentation est `ScriptedConversations` : un agent par canal, la file et l'arrêt de l'ADR 0008, la réponse écrite par un script. Les tests de la vue l'utilisent, de même que l'agent de démonstration : `SIDEKICKS_DEMO=1 cargo run` ouvre une conversation avec un agent nommé `demo` qui envoie une réponse Markdown fixe à 500 fragments par seconde et indique un usage du contexte qui grandit à chaque réponse (18 000 jetons sur 200 000, puis 12 000 de plus à chaque fois) ; avant son texte, chaque réponse modifie `notes.md` (une carte avec un diff) et lance les tests (une carte dont les 40 lignes de sortie commencent repliées) ; un message qui contient `loop` lui fait appeler un outil qui échoue sans cesse, jusqu'à Arrêter.
