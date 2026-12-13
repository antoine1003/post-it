# Projet : StickyBookmark — Application Portable de Post-its & Marque-pages

## 1. Vision & Objectifs
Créer une application desktop Windows **100% portable**, légère et esthétique permettant de gérer des notes rapides façon "post-its".
L'application doit pouvoir s'ancrer discrètement sur le bord droit de l'écran tel un **marque-page** rétractable et se minimiser dans la zone de notification (**System Tray**).

## 2. Stack Technique Imposée
- **Framework Desktop :** Tauri v2 (Rust backend + WebView2)
- **Frontend :** React 18+, TypeScript, Vite
- **Styling :** Tailwind CSS + Lucide React (icônes minimalistes)
- **Éditeur Rich-Text / Markdown :** TipTap (`@tiptap/react`, `@tiptap/starter-kit`, `@tiptap/extension-task-list`, `@tiptap/extension-task-item`, `@tiptap/extension-placeholder`)
- **Gestion d'état :** Zustand (léger, simple, réactif)

## 3. Contraintes de Portabilité (CRITIQUE)
- **Zéro dépendance AppData / Registre :** L'application ne doit JAMAIS écrire dans `%APPDATA%` ou `AppData/Local`.
- **Dossier de données relatif :** Au démarrage, le backend Rust doit résoudre le chemin du dossier parent de l'exécutable (`std::env::current_exe()`).
- Toutes les notes et configurations (`config.json`) doivent être stockées dans un sous-dossier `./data/` situé **au même niveau que l'exécutable** (créé automatiquement s'il n'existe pas).
- **Format des notes :** Chaque note est sauvegardée individuellement en fichier `.md` avec un en-tête YAML (frontmatter) contenant :
  - `id` (string)
  - `title` (string, optionnel)
  - `project` (string | null, optionnel — ex: `"Site Web"`, `"Perso"`, ou `null`)
  - `labels` (array de strings — ex: `["Urgent", "Idée"]`)
  - `color` (string — ex: `"yellow"`, `"blue"`, `"green"`, `"pink"`, `"purple"`, `"slate"`)
  - `pinned` (boolean)
  - `docked_edge` (boolean)
  - `updated_at` (ISO timestamp)

## 4. Fonctionnalités Clés & Comportement des Fenêtres

### A. Mode "Marque-page" (Docking sur le bord de l'écran)
- Fenêtre sans bordure (`decorations: false`), transparente (`transparent: true`), toujours au premier plan (`alwaysOnTop: true`).
- **État rétracté (Docked) :** Lorsque l'utilisateur clique sur l'icône "Marque-page", la fenêtre se déplace tout à droite de l'écran actif en ne laissant dépasser qu'une **languette verticale de 18px à 24px** reprenant la couleur dominante de la note (et éventuellement l'initiale du projet ou une icône).
- **Déploiement :** Au survol de la souris (`onMouseEnter` avec un léger délai anti-rebond de 150ms) ou au clic sur la languette, la fenêtre glisse fluidement vers la gauche pour révéler la note complète. Elle se rétracte lorsque la souris quitte la fenêtre (`onMouseLeave`), sauf si l'utilisateur est en train d'éditer le texte (focus actif) ou a épinglé la note ouverte.

### B. System Tray (Zone de notification en bas à droite)
- L'application ne quitte pas quand on ferme une fenêtre : elle reste active dans le System Tray.
- **Clic gauche sur l'icône Tray :** Affiche/masque toutes les notes actives.
- **Menu clic droit sur l'icône Tray :**
  - `Nouvelle note`
  - `Filtrer par projet` (sous-menu dynamique listant tous les projets existants + "Toutes les notes" + "Sans projet" pour afficher uniquement le contexte choisi)
  - `Afficher / Masquer tout`
  - `Rétracter toutes les notes en marque-pages`
  - `Quitter` (ferme proprement le processus)

### C. Éditeur, Couleurs, Projets & Tags
- **Association à un Projet (Optionnel) :**
  - En haut du post-it (discret sous la barre de titre), un sélecteur de projet compact (ex: badge `📁 Aucun projet` cliquable) permet de rattacher la note à un projet existant ou d'en créer un nouveau à la volée.
  - Les notes peuvent rester sans projet (`null`).
- **Système de couleurs par note :**
  - Palette prédéfinie de 6 à 8 thèmes harmonieux adaptés à la transparence (*glassmorphism*), avec déclinaison automatique clair/sombre (fond teinté subtil + bordure saturée + couleur d'accent pour les checkboxes et liens).
  - Sélecteur rapide via une rangée de pastilles colorées dans la barre supérieure.
  - La couleur s'applique aussi à la languette en mode "Marque-page".
- **Rendu Markdown en direct (WYSIWYG) :** Titres (`#`), gras, italique, listes à puces, blocs de code, et **cases à cocher interactives** (`- [ ]` transformé en checkbox cliquable).
- **Labels / Tags :** Possibilité d'ajouter plusieurs tags (ex: `#Urgent`, `#Idée`, `#Dev`) en bas du post-it pour catégoriser finement au sein d'un même projet.
- **Sauvegarde automatique :** Debounce de 500ms après chaque modification (texte, couleur, projet, tags) pour écrire sur le disque sans ralentir l'UI.

## 5. Directives de Design & UI/UX
- **Esthétique :** Minimaliste, moderne (inspiration Apple Notes / Raycast / Notion). Coins arrondis (`rounded-xl`), ombres portées douces, bordures fines (`1px solid rgba(255,255,255,0.15)`).
- **Barre de titre personnalisée (`data-tauri-drag-region`) :** Ultra-compacte (28px de haut) permettant de déplacer la note, changer sa couleur, l'épingler (`Always on top`), la basculer en mode "Marque-page" ou la masquer.
- **Hiérarchie visuelle claire dans la note :**
  1. Barre supérieure (actions fenêtre + pastilles couleur)
  2. En-tête contextuel discret : badge **Projet** (optionnel)
  3. Zone centrale : éditeur Markdown TipTap
  4. Pied de note compact : **Tags / Labels**
- **Typographie :** Police sans-serif propre (Inter ou système) pour le texte, monospace pour les blocs de code.

## 6. Plan d'Implémentation par Étapes (À suivre strictement)
Ne code pas tout d'un coup. Procède étape par étape et valide que la compilation passe à chaque palier :

1. **Étape 1 (Socle & Portabilité) :** Configurer `tauri.conf.json` (fenêtre frameless, transparente, permissions FS/Window) et implémenter les commandes Rust de lecture/écriture dans `./data/` relatif à l'exécutable (parsing YAML frontmatter incluant `project`, `labels`, `color`).
2. **Étape 2 (UI, Couleurs, Projet & Éditeur TipTap) :** Créer le composant Post-it avec barre de drag, sélecteur de couleurs, sélecteur de projet optionnel, gestion des labels et éditeur TipTap complet (Markdown + TaskList).
3. **Étape 3 (System Tray, Filtre Projet & Multi-fenêtres) :** Implémenter le menu System Tray en Rust avec le sous-menu dynamique de filtrage par projet et la gestion de plusieurs notes indépendantes.
4. **Étape 4 (Mode Marque-page) :** Implémenter le calcul des dimensions de l'écran (`current_monitor`), le positionnement sur le bord droit et la logique d'animation/survol sans clignotement.

## 7. Règles de Code
- **TypeScript strict :** Pas de `any`. Typer toutes les interfaces (`Note`, `NoteMetadata`, `NoteColor`, `AppConfig`).
- **Rust propre :** Utiliser `serde` et `serde_json` / `serde_yaml` pour la sérialisation, gérer les erreurs proprement avec `Result<T, String>` pour les commandes Tauri.
- **Performance :** Éviter les re-rendus inutiles dans React lors de la frappe.