# Référence : la fenêtre

La fenêtre est construite par le `Shell` de `sidekicks-ui` (`cargo doc -p sidekicks-ui --open`).

## Disposition

| Partie | Où | Ce qu'elle fait |
| --- | --- | --- |
| Barre du dock | bord gauche | un bouton par panneau (il l'affiche et déplie le dock), puis le bouton de repli (`«` / `»`) |
| Panneau du dock | après la barre | le panneau choisi ; sa largeur se règle en tirant le séparateur ou avec les flèches dessus (Début / Fin : le plus étroit / le plus large ; Entrée : replier) |
| Centre | le reste | la conversation ou la vue d'un agent (un texte d'accueil pour l'instant) |
| Barre d'état | en bas | la configuration utilisée, plus tard l'état des agents |

Le dock prend 24 % de la fenêtre au départ, entre 12 % et 50 %.

## Panneaux

| Identifiant | Titre | Icône | Contenu (ticket) |
| --- | --- | --- | --- |
| `channels` | Channels | `#` | les canaux (#69) |
| `agents` | Agents | `◎` | les agents et leur état |
| `settings` | Settings | `⚙` | l'éditeur de configuration (#36) ; jamais affiché au lancement |
| `logs` | Logs | `≡` | la sortie d'erreur des agents (#50) |

## La disposition enregistrée

`layout.json`, dans le dossier du fichier de configuration par défaut (`~/Library/Application Support/sidekicks/` sur macOS, `$XDG_CONFIG_HOME/sidekicks/` ou `~/.config/sidekicks/` sous Linux). Il est écrit à chaque changement et lu au lancement ; un fichier absent ou abîmé donne la disposition par défaut.

| Clé | Type | Défaut | Sens |
| --- | --- | --- | --- |
| `dock` | nombre | `24` | la part du dock dans la fenêtre, en %, gardée entre 12 et 50 |
| `collapsed` | booléen | `false` | si le dock est replié |
| `panel` | texte | `"channels"` | le panneau affiché ; un identifiant qui n'existe plus affiche le premier panneau ; `"settings"` est lu comme le panneau par défaut au lancement |

## macOS

La fenêtre n'a pas de barre de titre : le contenu passe sous les boutons de la fenêtre, et le dock, le panneau et le centre laissent 28 px en haut pour eux.
