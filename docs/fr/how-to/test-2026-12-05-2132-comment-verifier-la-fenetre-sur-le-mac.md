# Comment vérifier la fenêtre sur le Mac (guide de test, 2026-12-05)

Pour le propriétaire, sur le Mac : ce que les tests sans écran de #48 et #49 ne peuvent pas voir. Il s'applique à `main` après la fusion de #49 et n'est pas modifié ensuite.

1. `cargo run -p sidekicks`. Une fenêtre « Sidekicks » s'ouvre : la barre du dock à gauche (`#`, `◎`, `⚙`, `≡`, et `«` en bas), le panneau Channels, le texte d'accueil au centre, la barre d'état en bas.
2. **Barre de titre** : il n'y en a pas ; les trois boutons de la fenêtre sont en haut à gauche, et rien (boutons du dock, titre du panneau) n'est caché dessous.
3. **Couleurs** : avec macOS en mode clair la fenêtre est claire, en mode sombre elle est sombre (lu au lancement : changez l'apparence et relancez). Le texte est lisible partout, le séparateur entre panneaux est visible.
4. **Redimensionner** : tirez le séparateur entre le panneau et le centre ; il s'arrête vers 12 % et 50 % de la fenêtre. Cliquez sur le séparateur et utilisez les flèches, Début, Fin, Entrée (replie).
5. **Panneaux et repli** : chaque bouton du dock affiche son panneau ; `«` replie le dock (le centre prend la place), `»` le déplie.
6. **Disposition enregistrée** : choisissez Logs, élargissez le dock, quittez (⌘Q), relancez : Logs est affiché à la même largeur. Le fichier est `~/Library/Application Support/sidekicks/layout.json`.

À rapporter sur #49 : une capture dans chaque apparence, et tout ce qui diffère des étapes ci-dessus.
