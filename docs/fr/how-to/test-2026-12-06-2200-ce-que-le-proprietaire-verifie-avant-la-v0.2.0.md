# Ce que le propriétaire vérifie avant la v0.2.0 (guide de test, 2026-12-06)

Tout ce que le bac à sable ne peut pas vérifier dans la v0.2.0, parce qu'il faut une vraie fenêtre, VoiceOver ou de vrais agents sbx, en une page et dans l'ordre où le faire. Il s'applique à `main` après la fusion de #170 ; il n'est plus modifié ensuite. Signalez ce qui échoue avec le numéro de la partie (par exemple « 3.2 échoue : … ») ; une partie qui marche n'a pas besoin d'être signalée. Une fois les parties 1 à 6 faites, la version 0.2.0 (#110) peut être publiée.

## 0. Avant de commencer (sur le Mac)

```bash
git pull
scripts/setup-dev-env.sh --check      # puis scripts/setup-dev-env.sh s'il manque quelque chose
make check                            # doit se terminer sans erreur
```

Les parties 1 à 4 utilisent l'agent de démonstration, qui n'a besoin d'aucun bac à sable :

```bash
SIDEKICKS_DEMO=1 cargo run -p sidekicks
```

Faites-les une fois en apparence claire et une fois en apparence sombre (Réglages Système → Apparence, puis relancer).

## 1. La conversation (#57, #58, #59, #62)

1. Tapez un long message de plusieurs lignes : la zone de saisie grandit avec le texte jusqu'à environ un tiers de la fenêtre, puis défile. Entrée envoie, Maj+Entrée ajoute une ligne.
2. La réponse s'affiche au fil de l'eau sans clignoter : titres, listes, gras, citations et tableaux apparaissent à mesure qu'ils arrivent.
3. Un lien web de la réponse s'ouvre dans le navigateur par défaut au clic ou avec Entrée (les liens vers des fichiers ne font encore rien : #81).
4. Les blocs de code sont colorés (Rust, TOML, YAML…) et lisibles dans les deux apparences.
5. À droite de la ligne du tour, la jauge indique « contexte : 9 % (18k / 200k) » après la première réponse et grandit à chaque réponse.

## 2. Appels d'outils et permissions (#60, #61)

1. Chaque réponse montre d'abord une carte « notes.md » avec son diff : lignes retirées teintées de rouge, lignes ajoutées de vert, le reste neutre.
2. Une carte de permission apparaît (bord orange) : une phrase simple, `cargo test --workspace`, quatre boutons dont « Autoriser une fois » plein, et un discret « ■ Arrêter demo » à droite.
3. « Autoriser une fois » : la carte dit « Autorisé une fois. » et les tests tournent ; leur carte démarre repliée (40 lignes). Cliquez sur son en-tête, puis utilisez Entrée et Espace dessus : elle se déplie et se replie.
4. Envoyez un autre message et choisissez « Refuser juste cette fois » : « Refusé cette fois. », la carte des tests échoue (bord rouge) et la réponse commence par « I did not run the tests, as you asked. » (le texte de la démonstration est en anglais)
5. Envoyez un autre message et choisissez « Toujours autoriser dans cette session » : le message suivant ne demande plus.
6. Relancez, envoyez un message et appuyez sur Arrêter pendant que la carte de permission est ouverte : la carte dit « Sans réponse : la réponse a été arrêtée. » et la réponse se termine.
7. Envoyez un message contenant `loop` : des cartes d'outil en échec s'empilent, puis le bandeau dit « demo tourne en rond : 3 outils ont échoué d'affilée. », avec un bouton « ■ Arrêter demo ». Arrêter termine la réponse.
8. Rétrécissez la fenêtre : les boutons de la carte de permission passent à la ligne, un long titre de carte est coupé sur une ligne.

Les textes cités sont ceux de l'interface en français (`ui.language: fr`) ; en anglais, ce sont ceux du guide anglais.

## 3. Panneaux et erreurs (#50, #51, #52, #36)

Lancez sans la démonstration, avec votre configuration habituelle : `cargo run -p sidekicks`.

1. Le panneau Agents liste les agents de la configuration avec leur état. Ajoutez un agent avec `runtime: local` dans une copie de la configuration et ouvrez cette copie (Réglages → Ouvrir…) : sa ligne montre un message simple et quoi faire, en rouge ; « Détails techniques » se replie et se déplie à la souris, avec Entrée et Espace.
2. Réglages → Ouvrir… un chemin qui n'existe pas : l'erreur est expliquée avec quoi faire.
3. La barre d'état montre le nom du fichier et les nombres d'agents ; le panneau Journaux montre le journal d'un agent.
4. Mettez `ui.language: fr` dans la configuration, relancez : tous les textes de la fenêtre sont en français.

## 4. VoiceOver (#57, #60, #61, #52)

Activez VoiceOver (Cmd+F5) avec l'agent de démonstration.

1. Tab atteint la zone de saisie, le bouton Envoyer/Arrêter, chaque en-tête de carte d'outil et chaque bouton de permission ; chacun est lu avec son nom.
2. Une carte de permission est annoncée quand elle apparaît ; son résultat est lu une fois la réponse donnée.
3. Un en-tête de carte d'outil est lu avec son état (terminé, replié…).
4. Une erreur du panneau Agents est annoncée comme « Erreur : … ».

## 5. Les vrais agents (#170, #46, #159, #35)

Avec les bacs à sable des agents de démonstration créés (`sbx env create --force agents/claude`, et de même pour les autres que vous utilisez) et les agents déclarés dans votre configuration :

1. Compilez l'application et lancez-la **depuis le Finder** (pas depuis un terminal), par exemple `cargo build -p sidekicks` puis double-clic sur `target/debug/sidekicks` dans le Finder : ▶ sur un agent le démarre, ce qui montre que `sbx` a été trouvé grâce au `PATH` de connexion.
2. Pendant qu'un agent est prêt, changez ses `args` dans `config.yaml` avec un autre éditeur et enregistrez : sa ligne affiche « · à redémarrer pour appliquer les changements » ; ↻ le fait disparaître.
3. Avec les Réglages ouverts et rien de tapé, modifiez `config.yaml` à l'extérieur : le panneau montre le nouveau texte tout de suite. Tapez quelque chose sans enregistrer, modifiez à nouveau le fichier à l'extérieur : votre texte reste.
4. Ajoutez un agent dans le fichier : il apparaît arrêté. Retirez un agent qui tourne : il s'arrête et son `afterStop` s'exécute (son journal le dit).
5. Tuez un agent qui tourne depuis un terminal (`pkill -f claude-agent-acp`) : sa ligne passe tout de suite à `error` avec le code de sortie, et il n'est pas redémarré.
6. Avec des agents qui tournent, ouvrez un autre fichier (Ouvrir… ou Récents) : ils s'arrêtent, et le panneau et la barre d'état montrent le nouveau fichier.
7. Fermez la fenêtre avec des agents qui tournent, puis recommencez avec Cmd+Q : en 40 secondes environ l'application se termine et `ps aux | grep "sbx env exec"` ne montre plus rien.

Les vrais agents ne répondent pas encore dans une conversation : cela vient avec les canaux (#68, v0.3.0).

## 6. La CI et la publication

1. `make ci PR=<n>` a été lancé pour chaque pull request de la v0.2.0 (fait pendant le travail).
2. Signalez « v0.2.0 vérifiée » (ou ce qui a échoué) : le tag `v0.2.0` et la publication GitHub sont alors créés à partir des notes de version.
