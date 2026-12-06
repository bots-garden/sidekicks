// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Every text of the interface, in English and in French, side by side (ADR 0011).
//!
//! The table is one macro call: a key cannot exist without both texts, so a missing translation
//! does not compile. A test checks that both texts of a key use the same `{variables}`. Adding
//! the texts of a feature is part of that feature.

macro_rules! texts {
    ($( $(#[$doc:meta])* $key:ident => ($en:literal, $fr:literal), )*) => {
        /// A text of the interface. [`Text::render`] gives it in a language.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Text {
            $( $(#[$doc])* $key, )*
        }

        impl Text {
            /// Every text, in the order of the table.
            pub const ALL: &'static [Text] = &[$(Text::$key,)*];

            /// The text in `language`, its `{variables}` not yet filled in.
            #[must_use]
            pub const fn template(self, language: super::Language) -> &'static str {
                match (self, language) {
                    $(
                        (Text::$key, super::Language::English) => $en,
                        (Text::$key, super::Language::French) => $fr,
                    )*
                }
            }
        }
    };
}

texts! {
    /// The dock's Channels panel.
    PanelChannels => ("Channels", "Canaux"),
    /// The dock's Agents panel.
    PanelAgents => ("Agents", "Agents"),
    /// The dock's Settings panel.
    PanelSettings => ("Settings", "Réglages"),
    /// The dock's Logs panel.
    PanelLogs => ("Logs", "Journaux"),
    /// What the Channels panel will hold.
    ChannelsPlaceholder => ("The channels of this configuration will be listed here.", "Les canaux de cette configuration seront listés ici."),
    /// What the Settings panel will hold.
    SettingsPlaceholder => ("The configuration file will be edited here.", "Le fichier de configuration sera modifié ici."),
    /// The button that folds or unfolds the dock (its accessible name).
    FoldDock => ("Fold or unfold the dock", "Replier ou déplier le dock"),
    /// The list of the dock's buttons (its accessible name).
    DockPanels => ("Panels", "Panneaux"),
    /// The resizable group of the dock and the centre (its accessible name).
    DockAndCentre => ("Dock and centre", "Dock et centre"),
    /// The dock panel of the resizable group (its accessible name).
    Dock => ("Dock", "Dock"),
    /// The centre of the resizable group (its accessible name).
    Centre => ("Centre", "Centre"),
    /// The divider between the dock and the centre (its accessible name).
    ResizeDock => ("Resize the dock", "Redimensionner le dock"),
    /// The first line of the welcome text.
    Welcome => ("Welcome to Sidekicks.", "Bienvenue dans Sidekicks."),
    /// The second line of the welcome text.
    WelcomeNext => ("Channels, agents and settings arrive with the next versions.", "Les canaux, les agents et les réglages arrivent avec les prochaines versions."),
    /// The status line: the configuration file in use.
    StatusConfig => ("Configuration: {file}", "Configuration : {file}"),
    /// The list of the messages of a conversation (its accessible name).
    ConversationMessages => ("Messages", "Messages"),
    /// A conversation with no message yet.
    ConversationEmpty => ("Write your first message to {agent}.", "Écrivez votre premier message à {agent}."),
    /// The author of the person's own messages.
    MessageYou => ("You", "Vous"),
    /// A message of the person waiting for the answer being written to end.
    MessageQueued => ("waiting", "en attente"),
    /// An answer that has no words yet, or whose agent reasons.
    MessageThinking => ("thinking…", "réfléchit…"),
    /// An answer being written.
    MessageTyping => ("writing…", "écrit…"),
    /// An answer whose agent runs a tool.
    MessageUsingTool => ("using a tool…", "utilise un outil…"),
    /// The folded reasoning of an agent.
    MessageThought => ("Reasoning", "Réflexion"),
    /// An answer the person stopped.
    StopCancelled => ("Answer stopped.", "Réponse arrêtée."),
    /// An answer cut by the model's length limit.
    StopMaxTokens => ("Answer cut: the agent reached its length limit.", "Réponse coupée : l'agent a atteint sa limite de longueur."),
    /// An answer cut by the agent's limit of steps.
    StopMaxTurnRequests => ("Answer cut: the agent reached its maximum number of steps.", "Réponse coupée : l'agent a atteint son nombre maximal d'étapes."),
    /// An answer the agent refused to give.
    StopRefusal => ("The agent refused to answer.", "L'agent a refusé de répondre."),
    /// An answer that ended with an error, followed by the agent's explanation.
    MessageError => ("The answer ended with an error: {error}", "La réponse s'est terminée sur une erreur : {error}"),
    /// A message of the person that Stop dropped from the queue.
    MessageNotSent => ("Message not sent (answer stopped).", "Message non envoyé (réponse arrêtée)."),
    /// A tool call not started yet.
    ToolPending => ("waiting", "en attente"),
    /// A tool call running.
    ToolRunning => ("running", "en cours"),
    /// A tool call that succeeded.
    ToolDone => ("done", "terminé"),
    /// A tool call that failed.
    ToolFailed => ("failed", "échoué"),
    /// The header of a tool call card (its accessible name): its kind, its title, its status.
    ToolCardLabel => ("{kind}: {title} — {status}", "{kind} : {title} — {status}"),
    /// A tool call that reads files or data.
    ToolKindRead => ("Read", "Lecture"),
    /// A tool call that changes files.
    ToolKindEdit => ("Edit", "Modification"),
    /// A tool call that removes files or data.
    ToolKindDelete => ("Delete", "Suppression"),
    /// A tool call that moves or renames files.
    ToolKindMove => ("Move", "Déplacement"),
    /// A tool call that searches.
    ToolKindSearch => ("Search", "Recherche"),
    /// A tool call that runs a command.
    ToolKindExecute => ("Command", "Commande"),
    /// A tool call the agent uses to reason or plan.
    ToolKindThink => ("Reasoning", "Réflexion"),
    /// A tool call that fetches something from the network.
    ToolKindFetch => ("Web", "Web"),
    /// A tool call that switches the session's mode.
    ToolKindSwitchMode => ("Mode", "Mode"),
    /// Any other tool call.
    ToolKindOther => ("Tool", "Outil"),
    /// The title of what a tool was given, in its card.
    ToolInput => ("Input", "Entrée"),
    /// The title of what a tool gave back, in its card.
    ToolOutput => ("Output", "Sortie"),
    /// The title of a change to an existing file, in a tool call card.
    ToolChange => ("Change — {path}", "Modification — {path}"),
    /// The title of a file a tool creates, in a tool call card.
    ToolNewFile => ("New file — {path}", "Nouveau fichier — {path}"),
    /// Unchanged lines of a file left out of a diff.
    ToolSkippedLines => ("⋯ {count} unchanged lines", "⋯ {count} lignes inchangées"),
    /// The end of an output or a diff too long to be shown whole.
    ToolCut => ("… {count} more lines not shown", "… {count} lignes de plus non affichées"),
    /// A permission card (its accessible name): what the agent asks.
    PermissionCardLabel => ("Permission request: {request}", "Demande de permission : {request}"),
    /// What an agent asks: to read a file.
    PermissionAsksRead => ("{agent} wants to read a file", "{agent} veut lire un fichier"),
    /// What an agent asks: to change a file.
    PermissionAsksEdit => ("{agent} wants to change a file", "{agent} veut modifier un fichier"),
    /// What an agent asks: to delete a file.
    PermissionAsksDelete => ("{agent} wants to delete a file", "{agent} veut supprimer un fichier"),
    /// What an agent asks: to move or rename a file.
    PermissionAsksMove => ("{agent} wants to move or rename a file", "{agent} veut déplacer ou renommer un fichier"),
    /// What an agent asks: to search the files.
    PermissionAsksSearch => ("{agent} wants to search the files", "{agent} veut chercher dans les fichiers"),
    /// What an agent asks: to run a command.
    PermissionAsksExecute => ("{agent} wants to run a command", "{agent} veut exécuter une commande"),
    /// What an agent asks: to use a tool to reason.
    PermissionAsksThink => ("{agent} wants to think with a tool", "{agent} veut réfléchir avec un outil"),
    /// What an agent asks: to open a page on the internet.
    PermissionAsksFetch => ("{agent} wants to open a page on the internet", "{agent} veut consulter une page sur internet"),
    /// What an agent asks: to change how it works in this conversation.
    PermissionAsksSwitchMode => ("{agent} wants to change how it works", "{agent} veut changer sa façon de travailler"),
    /// What an agent asks: anything else.
    PermissionAsksOther => ("{agent} wants to use a tool", "{agent} veut utiliser un outil"),
    /// A permission whose action may destroy data.
    PermissionIrreversible => ("⚠ This may not be undoable: check before allowing.", "⚠ Action peut-être irréversible : vérifiez avant d'autoriser."),
    /// A permission asked again after refusals.
    PermissionInsists => ("{agent} insists after {count} refusals. You can stop it.", "{agent} insiste après {count} refus. Vous pouvez l'arrêter."),
    /// The folded technical details of a permission request.
    PermissionDetails => ("Technical details", "Détails techniques"),
    /// The button that allows this call only.
    PermissionAllowOnce => ("Allow once", "Autoriser une fois"),
    /// The button that allows this kind of call for the rest of the session.
    PermissionAllowAlways => ("Always allow in this session", "Toujours autoriser dans cette session"),
    /// The button that refuses this kind of call for the rest of the session: the main refusal.
    PermissionRejectAlways => ("Refuse for this session", "Refuser pour cette session"),
    /// The button that refuses this call only.
    PermissionRejectOnce => ("Refuse just this once", "Refuser juste cette fois"),
    /// The accessible description of an answer: the agent's own words for it.
    PermissionAgentWords => ("The agent calls it “{name}”", "L'agent l'appelle « {name} »"),
    /// The Stop button of a permission card (its accessible name).
    PermissionStop => ("Stop the answer of {agent}", "Arrêter la réponse de {agent}"),
    /// A permission answered: allowed once.
    PermissionAllowedOnce => ("Allowed once.", "Autorisé une fois."),
    /// A permission answered: allowed for the session.
    PermissionAllowedAlways => ("Allowed for this session.", "Autorisé pour cette session."),
    /// A permission answered: refused this time.
    PermissionRefusedOnce => ("Refused this time.", "Refusé cette fois."),
    /// A permission answered: refused for the session.
    PermissionRefusedAlways => ("Refused for this session.", "Refusé pour cette session."),
    /// A permission nobody answered: the answer was stopped.
    PermissionCancelled => ("Not answered: the answer was stopped.", "Sans réponse : la réponse a été arrêtée."),
    /// The turn line: an agent writes its answer.
    TurnAnswering => ("{agent} is answering…", "{agent} répond…"),
    /// The turn line: messages of the person waiting for the turn to end.
    TurnWaiting => ("{count} waiting", "{count} en attente"),
    /// The context usage gauge: the share of the agent's context window in use, and the tokens.
    Usage => ("context: {percent} % ({used} / {size})", "contexte : {percent} % ({used} / {size})"),
    /// The context usage gauge (its accessible name).
    UsageLabel => ("Context of {agent}", "Contexte de {agent}"),
    /// What the context usage gauge measures (its accessible description).
    UsageHint => ("Share of the agent's conversation memory already used", "Part de la mémoire de conversation de l'agent déjà utilisée"),
    /// The banner of an agent whose last tool calls all failed.
    Stuck => ("{agent} is going in circles: {count} tools failed in a row.", "{agent} tourne en rond : {count} outils ont échoué d'affilée."),
    /// The button of that banner.
    StopAgent => ("■ Stop {agent}", "■ Arrêter {agent}"),
    /// The message box (its accessible name).
    ComposerLabel => ("Your message", "Votre message"),
    /// What the empty message box says.
    ComposerPlaceholder => ("Write to {agent}…", "Écrivez à {agent}…"),
    /// The keys of the message box.
    ComposerHint => ("Enter to send · Shift+Enter for a new line · ↑ previous messages", "Entrée pour envoyer · Maj+Entrée pour une nouvelle ligne · ↑ messages précédents"),
    /// The button that sends the message.
    ComposerSend => ("Send", "Envoyer"),
    /// The button that stops the answer being written.
    ComposerStop => ("■ Stop", "■ Arrêter"),
    /// The Settings editor (its accessible name).
    SettingsEditor => ("Configuration file", "Fichier de configuration"),
    /// The Settings button that writes the file.
    SettingsSave => ("Save", "Enregistrer"),
    /// The Settings button that puts the file's text back in the editor.
    SettingsRevert => ("Revert", "Revenir au fichier"),
    /// Said once the file is written.
    SettingsSaved => ("Saved.", "Enregistré."),
    /// Said when the file could not be written.
    SettingsSaveFailed => ("Not saved: {error}", "Non enregistré : {error}"),
    /// The list of the problems of the text (its accessible name).
    SettingsProblems => ("Problems of the configuration", "Problèmes de la configuration"),
    /// Shown when the text has no problem.
    SettingsValid => ("No problem: the configuration is valid.", "Aucun problème : la configuration est valide."),
    /// The field where the path of another configuration is typed.
    SettingsOpenPath => ("Path of a configuration file", "Chemin d'un fichier de configuration"),
    /// The Settings button that opens the file typed.
    SettingsOpen => ("Open…", "Ouvrir…"),
    /// A recent file's button (its accessible name).
    SettingsOpenRecent => ("Open {file}", "Ouvrir {file}"),
    /// Said when another configuration could not be opened.
    SettingsOpenFailed => ("Cannot open {file}: {error}", "Impossible d'ouvrir {file} : {error}"),
    /// The title of the recent files.
    SettingsRecent => ("Recent files", "Fichiers récents"),
    /// The status line: one agent running.
    StatusAgentsOne => ("● {count} active agent", "● {count} agent actif"),
    /// The status line: no agent or several agents running.
    StatusAgentsOther => ("● {count} active agents", "● {count} agents actifs"),
    /// The status line: agents in the error state.
    StatusAgentsInError => ("{count} in error", "{count} en erreur"),
    /// Said where agents are listed when there is none.
    AgentsEmpty => ("No agent yet.", "Aucun agent pour le moment."),
    /// The row of buttons that chooses whose log is shown (its accessible name).
    LogsOf => ("Log of", "Journal de"),
    /// The lines of the log shown (its accessible name).
    LogLines => ("Log lines", "Lignes du journal"),
    /// The button that folds the list of agents: how many there are.
    AgentsCount => ("Agents ({count})", "Agents ({count})"),
    /// The button that folds or unfolds the list of agents (its accessible name).
    AgentsFold => ("Fold or unfold the list of agents", "Replier ou déplier la liste des agents"),
    /// The list of agents (its accessible name).
    AgentsList => ("Agents of this configuration", "Agents de cette configuration"),
    /// An agent's avatar and title: the button that opens its direct conversation.
    AgentOpen => ("Open the conversation with {agent}", "Ouvrir la conversation avec {agent}"),
    /// The button that opens an agent's view: its folder and its terminals.
    AgentFolder => ("Open the folder of {agent}", "Ouvrir le dossier de {agent}"),
    /// The button that starts an agent.
    AgentStart => ("Start {agent}", "Démarrer {agent}"),
    /// The button that restarts an agent.
    AgentRestart => ("Restart {agent}", "Redémarrer {agent}"),
    /// The button that stops an agent.
    AgentStop => ("Stop {agent}", "Arrêter {agent}"),
    /// The state `stopped`.
    StateStopped => ("stopped", "arrêté"),
    /// The state `starting`, or its last step (`connecting`).
    StateStarting => ("starting…", "démarre…"),
    /// The state `ready`.
    StateReady => ("ready", "prêt"),
    /// The state `busy`.
    StateBusy => ("busy", "occupé"),
    /// The state `error`.
    StateError => ("error", "erreur"),
    /// A start at its step `checking`: the sandbox is looked at.
    StepChecking => ("getting ready…", "se prépare…"),
    /// A start at its step `preparing`: the sandbox is created or started.
    StepPreparing => ("creating its sandbox…", "crée sa sandbox…"),
    /// Said in the Logs panel while the log shown is empty.
    LogsEmpty => ("Nothing yet: the log fills up when the agent starts.", "Rien pour l'instant : le journal se remplit quand l'agent démarre."),
}
