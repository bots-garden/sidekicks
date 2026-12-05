# Référence : le thème et le logo

L'apparence de Sidekicks se trouve dans `crates/sidekicks-ui/src/theme/` ; la documentation du code s'obtient avec `cargo doc -p sidekicks-ui --open`. Tout ce qui est dans un `SidekicksTheme` reçoit les couleurs de Sidekicks par les jetons de zgui-ui (`--zui-*`).

## `ui.theme`

| Valeur | Apparence |
| --- | --- |
| `light` | toujours claire |
| `dark` | toujours sombre |
| `system`, ou toute autre valeur | celle du bureau (sur macOS, lue à l'ouverture de la fenêtre : ADR 0002) |

## Couleurs

| Rôle | Clair | Sombre | Jetons zgui-ui |
| --- | --- | --- | --- |
| fond | `#f6f6f7` | `#18191d` | `background` |
| panneau | `#ffffff` | `#1f2025` | `card`, `popover`, `sidebar` |
| panneau 2 | `#f0f1f3` | `#26282e` | `secondary`, `muted`, `accent`, `sidebar-accent` |
| bordure | `#e2e3e6` | `#2f3138` | `border` |
| séparateur | `#c8cad0` | `#464a53` | `input`, `sidebar-border` |
| texte | `#1d1f24` | `#e6e7eb` | `foreground` et chaque `*-foreground` d'une surface |
| texte secondaire | `#686c77` | `#8b8f9a` | `muted-foreground` |
| accent | `#3667d0` | `#7aa2f7` | `primary`, `ring`, `sidebar-primary`, `sidebar-ring` |
| sur l'accent | `#ffffff` | `#18191d` | `primary-foreground`, `sidebar-primary-foreground` |
| danger | `#c9354f` | `#f7768e` | `destructive`, `danger` |
| succès | `#317b3f` | `#9ece6a` | `success` |
| avertissement | `#906313` | `#e0af68` | `warning` |
| sur une tonalité | `#ffffff` | `#18191d` | `destructive-`, `success-`, `warning-foreground` |
| fond du code | `#f4f5f7` | `#15161a` | (propre à Sidekicks) |

La base des arrondis est `8px` (`--zui-radius-base`) ; espacements, typographie, ombres et mouvements gardent les valeurs de zgui-ui.

## Règles de contraste (vérifiées par `cargo test -p sidekicks-ui`)

| Vérification | Minimum (WCAG AA) |
| --- | --- |
| texte, texte secondaire, accent, danger, succès et avertissement sur le fond, le panneau et le panneau 2 | 4,5:1 |
| le texte de chaque contrôle plein sur son remplissage | 4,5:1 |
| l'anneau de focus sur le fond, le panneau et le panneau 2 | 3:1 |

## Logo et icônes

Le logo s'appelle **Orbite** : vous au centre, vos agents en orbite autour de vous.

| Fichier dans `crates/sidekicks-ui/assets/` | Usage |
| --- | --- |
| `logo/sidekicks-mark.svg` | la marque sur fond clair |
| `logo/sidekicks-mark-dark.svg` | la marque sur fond sombre |
| `logo/sidekicks-favicon.svg` | 16 à 32 px, sans l'orbite |
| `logo/sidekicks-app-icon.svg`, `icons/appicon.svg` | l'icône de l'application (source des images ci-dessous) |
| `icons/appicon.png` | 1024 × 1024 |
| `icons/icons.icns`, `icons/appicon.icon/` | macOS |
| `icons/icon.ico` | Windows (après la 1.0.0) |

| Couleur du logo | Fond clair | Fond sombre |
| --- | --- | --- |
| orbite | `#c9cce8` | `#4a5078` |
| centre | `#1e2240` | `#ffffff` |
| sarcelle | `#12a39a` | `#2fd1c5` |
| corail | `#ff7a59` | `#ff7a59` |
